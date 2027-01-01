import { invoke } from "@tauri-apps/api/core";
import type {
  AccountInfo,
  DeviceInfo,
  iloaderAPI,
  TwoFactorCallbackParams,
  TwoFactorCallbackResponse,
} from "./client";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { AppError } from "./error";
import { toast } from "sonner";
import { emit, listen } from "@tauri-apps/api/event";
import type { Certificate } from "@/parts/settings/Certificates";
import type { PairingAppInfo } from "@/parts/settings/Pairing";
import { open } from "@tauri-apps/plugin-dialog";

export const tauriClient: iloaderAPI = {
  async init() {},

  async getDevices(): Promise<DeviceInfo[]> {
    const devices =
      await invoke<Array<{ Ok: DeviceInfo } | { Err: AppError }>>(
        "get_devices",
      );

    const validDevices: DeviceInfo[] = [];
    devices.forEach((result, index) => {
      if ("Ok" in result) {
        validDevices.push(result.Ok);
      } else if ("Err" in result) {
        toast.error(`Error loading device ${index}: ` + result.Err);
      }
    });

    return validDevices;
  },

  async openUrl(url: string): Promise<void> {
    return openUrl(url);
  },

  async login(
    email: string,
    password: string,
    anisetteServer: string,
    storeCredentials: boolean,
    get2FA: (
      params: TwoFactorCallbackParams,
    ) => Promise<TwoFactorCallbackResponse>,
    maxCertsReached: (certs: Certificate[]) => Promise<string[]>,
  ): Promise<void> {
    return new Promise(async (resolve, reject) => {
      const unlisten = await listen<TwoFactorCallbackParams>(
        "2fa-required",
        async (params) => {
          try {
            const code = await get2FA(params.payload);
            await emit("2fa-recieved", code);
          } catch (e) {
            reject(e);
          }
        },
      );

      await listen<Certificate[]>("max-certs-reached", async (params) => {
        try {
          const certs = await maxCertsReached(params.payload);
          await emit("max-certs-response", certs);
        } catch (e) {
          reject(e);
        }
      });

      try {
        await invoke("login", {
          email,
          password,
          anisetteServer,
          storeCredentials,
        });
      } catch (e) {
        reject(e);
      }

      await unlisten();

      resolve();
    });
  },
  logged_in_as: async function (): Promise<AccountInfo | null> {
    let account = await invoke<AccountInfo | null>("logged_in_as");
    return account;
  },
  listen: function <T>(
    event: string,
    callback: (data: T) => void,
  ): Promise<() => void> {
    return new Promise(async (resolve) => {
      const unlisten = await listen<T>(event, (e) => {
        callback(e.payload);
      });
      resolve(unlisten);
    });
  },

  sideloadOperation: function (downloadUrl, altsource): Promise<void> {
    return invoke("sideload_operation", { downloadUrl, altsource });
  },
  importOperation: function (path: string): Promise<void> {
    return invoke("import_operation", { path });
  },

  exportOperation: function (downloadUrl, altsource): Promise<void> {
    return invoke("export_operation", { downloadUrl, altsource });
  },
  selectDevice: function (device: DeviceInfo | null): Promise<void> {
    return invoke("select_device", { device });
  },
  get_selected_device: function (): Promise<DeviceInfo | null> {
    return invoke("get_selected_device");
  },
  getCertificates: function (): Promise<Certificate[]> {
    return invoke<Certificate[]>("get_certificates");
  },
  revokeCertificate: function (serialNumber: string): Promise<void> {
    return invoke("revoke_certificate", { serialNumber });
  },
  installedPairingApps: function (): Promise<PairingAppInfo[]> {
    return invoke<PairingAppInfo[]>("installed_pairing_apps");
  },
  cancelPairing: function (): Promise<void> {
    return invoke("cancel_pairing");
  },
  deleteStoredPairing: function (): Promise<void> {
    return invoke("delete_stored_pairing");
  },
  placePairingApp: function (appInfo: PairingAppInfo): Promise<void> {
    return invoke("place_pairing_cmd", {
      bundleId: appInfo.bundleId,
      path: appInfo.path,
    });
  },
  logout: function (): Promise<void> {
    return invoke("logout");
  },
  initiateWirelessPairing: function (): Promise<DeviceInfo> {
    return invoke<DeviceInfo>("connect_new_wireless");
  },
  listWirelessDevices: function (): Promise<DeviceInfo[]> {
    return invoke<DeviceInfo[]>("list_wireless_devices");
  },
  reconnectWirelessDevice: function (
    deviceInfo: DeviceInfo,
  ): Promise<DeviceInfo> {
    return invoke<DeviceInfo>("reconnect_wireless_device", { deviceInfo });
  },
  resetWirelessPairing: function (): Promise<void> {
    return invoke("reset_wireless_pairing");
  },
  deleteAccount: function (email: string): Promise<void> {
    return invoke("delete_account", { email });
  },
  selectIpa: async function (): Promise<[string, string] | null> {
    const file = await open({
      multiple: false,
      directory: false,
      filters: [
        {
          name: "IPA Files",
          extensions: ["ipa"],
        },
      ],
    });
    let name = (file?.split("/").pop() ?? "").split("\\").pop() ?? "";
    return file ? [name, file] : null;
  },
  resetAnisetteState: function (): Promise<boolean> {
    return invoke<boolean>("reset_anisette_state");
  },
};
