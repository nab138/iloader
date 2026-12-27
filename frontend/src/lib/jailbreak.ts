const COMPAT_ENDPOINT = "https://api.appledb.dev/compat/";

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
  let text = await resp.text();
  if (!text) {
    return null;
  }
  let response = JSON.parse(text) as AppleDbCompatResponse;
  console.log(response[0]);
  let entry = response.find((entry) => entry.priority === 0);
  if (!entry) {
    entry = response[0];
  }
  return entry;
}

import jailbreakAppData from "../../../jailbreaks.json";

export type JailbreakApp = {
  name: string;
  iconOverride?: string;
  downloadUrl: string;
};

export const jailbreaks: JailbreakApp[] = jailbreakAppData;
