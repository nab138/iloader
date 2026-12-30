import jailbreakAppData from "../../../apps/jailbreaks.json";
import trollstoreAppData from "../../../apps/trollstore.json";
import type { AppleDbDevice } from "./appledb";
import { isIosVersionAtLeast, isIosVersionAtMost } from "./utils";

export interface CompatibilityRule {
  // Inclusive minimum
  minVersion?: string;
  // Inclusive maximum
  maxVersion?: string;
  // reject if AppleDB beta = true
  allowBeta?: boolean;
  // AppleDB beta = true
  betaOnly?: boolean;
  builds?: string[];
  excludeBuilds?: string[];
  productTypes?: string[];
  // AppleDB device.arch
  archs?: string[];
  //  AppleDB device.soc
  socs?: string[];
  // AppleDB device.type
  deviceTypes?: string[];
}

export interface JailbreakDownloadRule extends CompatibilityRule {
  url: string;
}

export interface TrollStoreRule extends CompatibilityRule {
  url?: string;
}

export interface JailbreakGuides {
  sideload?: string;
  trollstore?: string;
}

interface JailbreakAppBase {
  name: string;
  iconOverride?: string;
  guides: JailbreakGuides;
}

export type JailbreakApp = JailbreakAppBase &
  (
    | { downloadUrl: string; downloads?: never }
    | { downloadUrl?: never; downloads: JailbreakDownloadRule[] }
  );

export interface TrollStoreEntry {
  name: string;
  guide: string;
  // Ordered rules (most specific first)
  downloads: TrollStoreRule[];
}

export type JailbreaksManifest = JailbreakApp[];
export type TrollStoreManifest = TrollStoreEntry[];

export interface DeviceMatchContext {
  version: string;
  build: string;
  productType: string;
  device: AppleDbDevice;
  isBeta: boolean;
}

export function matchesCompatibilityRule(
  rule: CompatibilityRule,
  ctx: DeviceMatchContext,
): boolean {
  if (rule.minVersion && !isIosVersionAtLeast(ctx.version, rule.minVersion)) {
    return false;
  }
  if (rule.maxVersion && !isIosVersionAtMost(ctx.version, rule.maxVersion)) {
    return false;
  }
  if (rule.allowBeta === false && ctx.isBeta) {
    return false;
  }
  if (rule.betaOnly && !ctx.isBeta) {
    return false;
  }
  if (rule.builds && !rule.builds.includes(ctx.build)) {
    return false;
  }
  if (rule.excludeBuilds?.includes(ctx.build)) {
    return false;
  }
  if (rule.productTypes && !rule.productTypes.includes(ctx.productType)) {
    return false;
  }
  if (rule.archs && !rule.archs.includes(ctx.device.arch)) {
    return false;
  }
  if (rule.socs && !rule.socs.includes(ctx.device.soc)) {
    return false;
  }
  if (rule.deviceTypes && !rule.deviceTypes.includes(ctx.device.type)) {
    return false;
  }
  return true;
}

export function getJailbreakDownloadUrl(
  jailbreak: JailbreakApp,
  ctx: DeviceMatchContext,
): string | null {
  if (jailbreak.downloadUrl) {
    return jailbreak.downloadUrl;
  }
  if (!jailbreak.downloads) {
    return null;
  }
  const match = jailbreak.downloads.find((rule) =>
    matchesCompatibilityRule(rule, ctx),
  );
  return match?.url ?? null;
}

export type TrollStoreMatch = { entry: TrollStoreEntry; rule: TrollStoreRule };
export function getTrollStoreMatch(
  manifest: TrollStoreManifest,
  ctx: DeviceMatchContext,
): TrollStoreMatch | null {
  for (const entry of manifest) {
    const rule = entry.downloads.find((r) => matchesCompatibilityRule(r, ctx));
    if (rule) {
      return { entry, rule };
    }
  }
  return null;
}

export const jailbreaks: JailbreaksManifest = jailbreakAppData;
export const trollstore: TrollStoreManifest = trollstoreAppData;
