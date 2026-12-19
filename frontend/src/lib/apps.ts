export type App = {
  name: string;
  placePairing?: boolean;
  successMessageKey?: string;
  iconUrl?: string;
  variants: Variant[];
};

export type Variant =
  | {
      name: string;
      downloadUrl: string;
      altSourceUrl?: never;
    }
  | {
      name: string;
      downloadUrl?: never;
      altSourceUrl: string;
    };

import appData from "../../../apps.json";

export const apps: App[] = appData;

import jailbreakAppData from "../../../jailbreaks.json";

export const jailbreaks: App[] = jailbreakAppData;
