export type App = {
  name: string;
  placePairing?: boolean;
  successMessageKey?: string;
  iconUrl?: string;
  variants: Variant[];
  minVersion?: string;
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

import appData from "../../../apps/apps.json";

export const apps: App[] = appData;
