import { isIosVersionAtLeast } from "./utils";

const COMPAT_ENDPOINT = "https://api.appledb.dev/compat/";
const DEVICE_ENDPOINT = "https://api.appledb.dev/device/";
const IOS_ENDPOINT = "https://api.appledb.dev/ios/";

export type AppleDbCompatResponse = JailbreakEntry[];

export interface JailbreakEntry {
  name: string;
  hideFromGuide: boolean;
  priority?: number;
  info: JailbreakInfo;
  compatibility: JailbreakCompatibility[];
}

export interface JailbreakInfo {
  website?: JailbreakWebsite;
  guide?: JailbreakGuide[];
  latestVer: string;
  icon?: string;
  notes?: string;
  type: string;
  firmwares: string[];
}

export interface JailbreakWebsite {
  name: string;
  url: string;
  external: boolean;
}

export interface JailbreakGuide {
  text: string;
  name: string;
  url: string;
  pkgman: string;
  validGuide: boolean;
  updateLink?: JailbreakUpdateLink[];
  devices?: string[];
  firmwares?: string[];
}

export interface JailbreakUpdateLink {
  text: string;
  link: string;
}

export interface JailbreakCompatibility {
  devices: string[];
  firmwares: string[];
}

export async function getDeviceJailbreak(
  model: string,
  build: string,
): Promise<JailbreakEntry | null> {
  let resp = await fetch(COMPAT_ENDPOINT + model + "/" + build + ".json");
  if (!resp.ok) {
    console.warn(
      "Could not fetch jailbreak info for model: " +
        model +
        ", build: " +
        build,
    );
    return null;
  }
  const response = (await resp.json()) as AppleDbCompatResponse;
  let entry = response.find((entry) => entry.priority === 0);
  if (!entry) {
    entry = response[0];
  }
  return entry;
}

export interface AppleDbDevice {
  arch: string;
  soc: string;
  type: string;
}

export async function getDeviceInfo(
  model: string,
): Promise<AppleDbDevice | null> {
  let resp = await fetch(DEVICE_ENDPOINT + model + ".json");
  if (resp.ok) {
    return (await resp.json()) as AppleDbDevice;
  }
  console.warn("Could not fetch device info for model: " + model);
  return null;
}

export interface AppleDbIos {
  beta?: boolean;
}

export interface AppleDbIos {
  beta?: boolean;
}

export async function getIosInfo(
  build: string,
  version: string,
  device_type: string,
): Promise<AppleDbIos | null> {
  const primary =
    device_type === "iPad" && isIosVersionAtLeast(version, "13.0")
      ? "iPadOS"
      : "iOS";
  const candidates =
    device_type === "iPad"
      ? [primary, primary === "iPadOS" ? "iOS" : "iPadOS"]
      : [primary];

  for (const osStr of candidates) {
    const resp = await fetch(`${IOS_ENDPOINT}${osStr};${build}.json`);
    if (resp.ok) {
      return (await resp.json()) as AppleDbIos;
    }
  }
  console.warn(
    `Could not fetch iOS info for build: ${build}, version: ${version}, device_type: ${device_type}`,
  );
  return null;
}
