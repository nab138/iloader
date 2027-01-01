import initWasm, {
  get_devices,
  login,
  logged_in_as,
  get_selected_device,
  get_certificates,
  revoke_certificate,
  cancel_pairing,
  delete_stored_pairing,
  installed_pairing_apps,
  place_pairing_file,
  logout,
  sideload_operation,
  export_operation,
  import_operation,
  reset_anisette_state,
} from "iloader-wasm";
import type {
  AccountInfo,
  DeviceInfo,
  iloaderAPI,
  TwoFactorCallbackParams,
  TwoFactorCallbackResponse,
} from "./client";
import type { Certificate } from "@/parts/settings/Certificates";
import type { PairingAppInfo } from "@/parts/settings/Pairing";

export const wasmClient: iloaderAPI = {
  async init() {
    await initWasm();
  },

  async getDevices(): Promise<DeviceInfo[]> {
    return get_devices();
  },

  async openUrl(url: string): Promise<void> {
    window.open(url, "_blank");
  },

  async login(
    email: string,
    password: string,
    anisette_server: string,
    store_credentials: boolean,
    get2FA: (
      params: TwoFactorCallbackParams,
    ) => Promise<TwoFactorCallbackResponse>,
    maxCertsReached: (certs: Certificate[]) => Promise<string[]>,
  ): Promise<void> {
    if (store_credentials) {
      console.warn("Cannot store credentials on web, use a password manager");
    }
    return login(email, password, anisette_server, get2FA, maxCertsReached);
  },
  logged_in_as: async function (): Promise<AccountInfo | null> {
    return new Promise(async (resolve) => {
      const result = await logged_in_as();
      if (result === undefined) {
        resolve(null);
        return;
      }
      resolve(result);
    });
  },
  listen: function <T>(
    event: string,
    callback: (data: T) => void,
  ): Promise<() => void> {
    return new Promise((resolve) => {
      const handler = (e: CustomEvent) => {
        if (e.type === event) {
          callback(e.detail as T);
        }
      };
      window.addEventListener(event, handler as EventListener);
      resolve(() =>
        window.removeEventListener(event, handler as EventListener),
      );
    });
  },

  selectDevice: function (_: DeviceInfo | null): Promise<void> {
    return Promise.resolve();
  },
  get_selected_device: async function (): Promise<DeviceInfo | null> {
    let device = await get_selected_device();
    if (device === undefined || device === null) {
      return null;
    }
    return device;
  },
  getCertificates: function (): Promise<Certificate[]> {
    return new Promise(async (resolve, reject) => {
      try {
        const certificates = await get_certificates();
        resolve(certificates);
      } catch (error) {
        reject(error);
      }
    });
  },
  revokeCertificate: function (serialNumber: string): Promise<void> {
    return new Promise(async (resolve, reject) => {
      try {
        await revoke_certificate(serialNumber);
        resolve();
      } catch (error) {
        reject(error);
      }
    });
  },
  installedPairingApps: function (): Promise<PairingAppInfo[]> {
    return new Promise(async (resolve, reject) => {
      try {
        const apps = await installed_pairing_apps();
        resolve(apps);
      } catch (error) {
        reject(error);
      }
    });
  },
  cancelPairing: function (): Promise<void> {
    return new Promise((resolve, reject) => {
      try {
        cancel_pairing();
        resolve();
      } catch (error) {
        reject(error);
      }
    });
  },
  deleteStoredPairing: function (): Promise<void> {
    return new Promise((resolve, reject) => {
      try {
        delete_stored_pairing();
        resolve();
      } catch (error) {
        reject(error);
      }
    });
  },

  placePairingApp: function (appInfo: PairingAppInfo): Promise<void> {
    return new Promise((resolve, reject) => {
      try {
        place_pairing_file(appInfo.bundleId, appInfo.path);
        resolve();
      } catch (error) {
        reject(error);
      }
    });
  },

  logout: function (): Promise<void> {
    return new Promise((resolve, reject) => {
      try {
        logout();
        resolve();
      } catch (error) {
        reject(error);
      }
    });
  },
  initiateWirelessPairing: function (): Promise<DeviceInfo> {
    throw new Error(
      "Wireless pairing is not supported in the web version of iloader.",
    );
  },
  listWirelessDevices: function (): Promise<DeviceInfo[]> {
    throw new Error(
      "Wireless pairing is not supported in the web version of iloader.",
    );
  },
  reconnectWirelessDevice: function (_: DeviceInfo): Promise<DeviceInfo> {
    throw new Error(
      "Wireless pairing is not supported in the web version of iloader.",
    );
  },
  resetWirelessPairing() {
    throw new Error(
      "Wireless pairing is not supported in the web version of iloader.",
    );
  },

  deleteAccount: function (_: string): Promise<void> {
    throw new Error("Saving credentials is not supported on web");
  },
  sideloadOperation: function (
    downloadUrl: string,
    altsource: boolean,
  ): Promise<void> {
    return sideload_operation(downloadUrl, altsource);
  },
  exportOperation: function (
    downloadUrl: string,
    altsource: boolean,
  ): Promise<void> {
    return export_operation(downloadUrl, altsource);
  },
  importOperation: function (path: string): Promise<void> {
    return import_operation(path);
  },
  selectIpa: function (): Promise<[string, string] | null> {
    let input = document.createElement("input");
    input.type = "file";
    input.accept = ".ipa,application/zip";
    input.multiple = false;
    return new Promise((resolve) => {
      input.onchange = () => {
        if (input.files && input.files.length > 0) {
          resolve([input.files[0].name, URL.createObjectURL(input.files[0])]);
        } else {
          resolve(null);
        }
      };
      input.click();
    });
  },
  resetAnisetteState: function (): Promise<boolean> {
    return new Promise((resolve, reject) => {
      try {
        resolve(reset_anisette_state());
      } catch (error) {
        reject(error);
      }
    });
  },
};
