import React, {
  createContext,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
import type { AccountInfo, DeviceInfo } from "./client";
import { client } from "@/App";
import {
  getDeviceJailbreak,
  jailbreaks,
  type JailbreakApp,
  type JailbreakEntry,
} from "./jailbreak";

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
  jailbreakApp: JailbreakApp | null;
  jailbreakMenuOpen: boolean;
  setJailbreakMenuOpen: React.Dispatch<React.SetStateAction<boolean>>;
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
});

export const SideloaderProvider: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => {
  const [selectedDevice, setSelectedDevice] = useState<DeviceInfo | null>(null);
  const [loggedInAs, setLoggedInAs] = useState<AccountInfo | null>(null);
  const [guidedStep, setGuidedStep] = useState<number>(1);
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
  const [jailbreakApp, setJailbreakApp] = useState<JailbreakApp | null>(null);
  const [jailbreakMenuOpen, setJailbreakMenuOpen] = useState<boolean>(false);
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
      // const jailbreakInfo = await getDeviceJailbreak("iPhone12,1", "19B74");
      const jailbreakInfo = await getDeviceJailbreak(
        selectedDevice.model,
        selectedDevice.build,
      );
      console.log("Jailbreak Found:", jailbreakInfo);
      setJailbreakInfo(jailbreakInfo);
    })();
  }, [selectedDevice]);

  useEffect(() => {
    if (jailbreakInfo) {
      const app = jailbreaks.find((app) => app.name === jailbreakInfo?.name);
      setJailbreakApp(app ?? null);
    } else {
      setJailbreakApp(null);
    }
  }, [jailbreakInfo, jailbreaks]);

  return (
    <SideloaderContext.Provider
      value={{
        selectedDevice,
        setSelectedDevice,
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
      }}
    >
      {children}
    </SideloaderContext.Provider>
  );
};

export const useSideloader = () => {
  return useContext(SideloaderContext);
};
