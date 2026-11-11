import type { Certificate } from "@/parts/settings/Certificates";
import type { PairingAppInfo } from "@/parts/settings/Pairing";

export type DeviceInfo = {
  udid: string;
  name: string;
  connection_type: ConnectionType;
  version: string;
};

export enum ConnectionType {
  USB = 0,
  Network = 1,
  WebUSB = 2,
  Unknown = 3,
  WirelesslyPaired = 4,
}

export type AccountInfo = {
  email: string;
  first_name: string;
  last_name: string;
};

export type TrustedNumber = {
  numberWithDialCode: String;
  lastTwoDigits: String;
  pushMode: String;
  id: number;
};

export type TwoFactorCallbackParams = {
  unknown: boolean;
  sms: boolean;
  numbers: TrustedNumber[];
  selectedNumberId: number | null;
  lastError: string | null;
};

export type TwoFactorCallbackResponse =
  | "SendToDevices"
  | "ResendCode"
  | "Abort"
  | { SubmitCode: string }
  | { SendSms: number };

export interface iloaderAPI {
  init(): Promise<void>;
  openUrl(url: string): Promise<void>;
  getDevices(): Promise<DeviceInfo[]>;
  selectDevice(deviceInfo: DeviceInfo): Promise<void>;
  login(
    email: string,
    password: string | null,
    anisette_server: string,
    store_credentials: boolean,
    get2FA: (
      params: TwoFactorCallbackParams,
    ) => Promise<TwoFactorCallbackResponse>,
    maxCertsReached: (certs: Certificate[]) => Promise<string[] | null>,
  ): Promise<void>;
  logged_in_as(): Promise<AccountInfo | null>;
  get_selected_device(): Promise<DeviceInfo | null>;

  listen<T>(event: string, callback: (data: T) => void): Promise<() => void>;

  installSidestoreOperation(
    nightly: boolean,
    livecontainer: boolean,
  ): Promise<void>;
  exportAppOperation(nightly: boolean, livecontainer: boolean): Promise<void>;
  installAltstoreOperation(): Promise<void>;
  exportAltStoreOperation(): Promise<void>;
  installAppOperation(): Promise<void>;

  getCertificates(): Promise<Certificate[]>;

  revokeCertificate(serialNumber: string): Promise<void>;
  installedPairingApps(): Promise<PairingAppInfo[]>;
  cancelPairing(): Promise<void>;
  deleteStoredPairing(): Promise<void>;
  placePairingApp(appInfo: PairingAppInfo): Promise<void>;
  logout(): Promise<void>;
  initiateWirelessPairing(): Promise<DeviceInfo>;
  listWirelessDevices(): Promise<DeviceInfo[]>;
  reconnectWirelessDevice(device: DeviceInfo): Promise<DeviceInfo>;
  resetWirelessPairing(): Promise<void>;
  deleteAccount(email: string): Promise<void>;
}

let clientInstance: iloaderAPI | null = null;

export async function getClient(): Promise<iloaderAPI> {
  if (clientInstance) return clientInstance;

  if (__TAURI_BUILD__ || "__TAURI_INTERNALS__" in window) {
    const { tauriClient } = await import("./tauriClient");
    clientInstance = tauriClient;
  } else {
    const { wasmClient } = await import("./wasmClient");
    clientInstance = wasmClient;
  }

  return clientInstance;
}
