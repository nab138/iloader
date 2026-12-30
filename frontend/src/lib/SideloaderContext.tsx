import React, {
  createContext,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
import { ConnectionType, type AccountInfo, type DeviceInfo } from "./client";
import { client } from "@/App";
import {
  getJailbreakDownloadUrl,
  getTrollStoreMatch,
  jailbreaks,
  trollstore,
  type DeviceMatchContext,
  type JailbreakApp,
  type TrollStoreMatch,
} from "./jailbreak";
import {
  getDeviceInfo,
  getDeviceJailbreak,
  getIosInfo,
  type JailbreakEntry,
} from "./appledb";

export const SideloaderContext = createContext<{
  selectedDevice: DeviceInfo | null;
  setSelectedDevice: React.Dispatch<React.SetStateAction<DeviceInfo | null>>;
  loggedInAs: AccountInfo | null;
  setLoggedInAs: React.Dispatch<React.SetStateAction<AccountInfo | null>>;
  guidedStep: number;
  setGuidedStep: React.Dispatch<React.SetStateAction<number>>;
  devices: DeviceInfo[];
  setDevices: React.Dispatch<React.SetStateAction<DeviceInfo[]>>;
  isPairing: boolean;
  setIsPairing: React.Dispatch<React.SetStateAction<boolean>>;
  waitingToPair: string | null | undefined;
  setWaitingToPair: React.Dispatch<
    React.SetStateAction<string | null | undefined>
  >;
  wirelessPairingState: string | null;
  setWirelessPairingState: React.Dispatch<React.SetStateAction<string | null>>;
  wirelesslyPairedDevices: DeviceInfo[];
  setWirelesslyPairedDevices: React.Dispatch<
    React.SetStateAction<DeviceInfo[]>
  >;
  jailbreakInfo: JailbreakEntry | null;
  jailbreakApp: [JailbreakApp, string] | null;
  jailbreakMenuOpen: boolean;
  setJailbreakMenuOpen: React.Dispatch<React.SetStateAction<boolean>>;
  deviceMatchContext: DeviceMatchContext | null;
  trollstoreMatch: TrollStoreMatch | null;
}>({
  selectedDevice: null,
  loggedInAs: null,
  setSelectedDevice: () => {},
  setLoggedInAs: () => {},
  guidedStep: 1,
  setGuidedStep: () => {},
  devices: [],
  setDevices: () => {},
  isPairing: false,
  setIsPairing: () => {},
  waitingToPair: null,
  setWaitingToPair: () => {},
  wirelessPairingState: null,
  setWirelessPairingState: () => {},
  wirelesslyPairedDevices: [],
  setWirelesslyPairedDevices: () => {},
  jailbreakInfo: null,
  jailbreakApp: null,
  jailbreakMenuOpen: false,
  setJailbreakMenuOpen: () => {},
  deviceMatchContext: null,
  trollstoreMatch: null,
});

export const SideloaderProvider: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => {
  const [selectedDevice, setSelectedDevice] = useState<DeviceInfo | null>({
    udid: "00000000-0000-0000-0000-000000000002",
    name: "Test iPhone 13 Pro (16.3)",
    connection_type: ConnectionType.USB,
    version: "16.3",
    build: "20D47",
    model: "iPhone14,2",
  });
  const [loggedInAs, setLoggedInAs] = useState<AccountInfo | null>(null);
  const [guidedStep, setGuidedStep] = useState<number>(3);
  const [devices, setDevices] = useState<DeviceInfo[]>([]);
  const [isPairing, setIsPairing] = useState<boolean>(false);
  const [wirelessPairingState, setWirelessPairingState] = useState<
    string | null
  >(null);
  const [waitingToPair, setWaitingToPair] = useState<string | null | undefined>(
    null,
  );
  const [wirelesslyPairedDevices, setWirelesslyPairedDevices] = useState<
    DeviceInfo[]
  >([]);
  const [jailbreakInfo, setJailbreakInfo] = useState<JailbreakEntry | null>(
    null,
  );
  const [jailbreakApp, setJailbreakApp] = useState<
    [JailbreakApp, string] | null
  >(null);
  const [jailbreakMenuOpen, setJailbreakMenuOpen] = useState<boolean>(false);
  const [deviceMatchContext, setDeviceMatchContext] =
    useState<DeviceMatchContext | null>(null);
  const [trollstoreMatch, setTrollstoreMatch] =
    useState<TrollStoreMatch | null>(null);
  let unlistenRef = useRef<(() => void) | null>(null);

  useEffect(() => {
    if ("__TAURI_INTERNALS__" in window && !unlistenRef.current) {
      client.listen<string>("wireless-pin", (pin) => {
        setWirelessPairingState(pin);
      });
    }

    return () => {
      if (unlistenRef.current) {
        unlistenRef.current();
      }
    };
  }, []);

  useEffect(() => {
    if (!selectedDevice) {
      setJailbreakInfo(null);
      setJailbreakApp(null);
      return;
    }
    (async () => {
      const jailbreakInfoPromise = getDeviceJailbreak(
        selectedDevice.model,
        selectedDevice.build,
      );
      const deviceInfoPromise = getDeviceInfo(selectedDevice.model);

      const [jailbreakInfo, deviceInfo] = await Promise.all([
        jailbreakInfoPromise,
        deviceInfoPromise,
      ]);
      const versionInfo = await getIosInfo(
        selectedDevice.build,
        selectedDevice.version,
        deviceInfo?.type ?? "iPhone",
      );
      if (deviceInfo && versionInfo) {
        setDeviceMatchContext({
          version: selectedDevice.version,
          build: selectedDevice.build,
          productType: selectedDevice.model,
          device: deviceInfo,
          isBeta: versionInfo.beta ?? false,
        });
      }
      setJailbreakInfo(jailbreakInfo);
    })();
  }, [selectedDevice]);

  useEffect(() => {
    if (jailbreakInfo) {
      const app = jailbreaks.find((app) => app.name === jailbreakInfo?.name);
      if (app && deviceMatchContext) {
        let downloadUrl = getJailbreakDownloadUrl(app, deviceMatchContext);
        if (downloadUrl) {
          setJailbreakApp([app, downloadUrl]);
        } else {
          setJailbreakApp(null);
        }
      } else {
        setJailbreakApp(null);
      }
    } else {
      setJailbreakApp(null);
    }
  }, [jailbreakInfo, jailbreaks, deviceMatchContext]);

  useEffect(() => {
    if (deviceMatchContext) {
      const match = getTrollStoreMatch(trollstore, deviceMatchContext);
      if (match) {
        setTrollstoreMatch(match);
      } else {
        setTrollstoreMatch(null);
      }
    } else {
      setTrollstoreMatch(null);
    }
  }, [trollstore, deviceMatchContext]);

  const [dummy, setDummy] = useState<DeviceInfo | null>(null);

  return (
    <SideloaderContext.Provider
      value={{
        selectedDevice,
        setSelectedDevice: setDummy,
        loggedInAs,
        setLoggedInAs,
        guidedStep,
        setGuidedStep,
        devices,
        setDevices,
        isPairing,
        setIsPairing,
        waitingToPair,
        setWaitingToPair,
        wirelessPairingState,
        setWirelessPairingState,
        wirelesslyPairedDevices,
        setWirelesslyPairedDevices,
        jailbreakInfo,
        jailbreakApp,
        jailbreakMenuOpen,
        setJailbreakMenuOpen,
        deviceMatchContext,
        trollstoreMatch,
      }}
    >
      {children}
    </SideloaderContext.Provider>
  );
};

export const useSideloader = () => {
  return useContext(SideloaderContext);
};
