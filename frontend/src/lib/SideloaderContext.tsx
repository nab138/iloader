import React, {
  createContext,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
import type { AccountInfo, DeviceInfo } from "./client";
import type { variant } from "@/parts/Install";
import { client } from "@/App";

export const SideloaderContext = createContext<{
  selectedDevice: DeviceInfo | null;
  setSelectedDevice: React.Dispatch<React.SetStateAction<DeviceInfo | null>>;
  loggedInAs: AccountInfo | null;
  setLoggedInAs: React.Dispatch<React.SetStateAction<AccountInfo | null>>;
  guidedStep: number;
  setGuidedStep: React.Dispatch<React.SetStateAction<number>>;
  devices: DeviceInfo[];
  setDevices: React.Dispatch<React.SetStateAction<DeviceInfo[]>>;
  variant: variant;
  setVariant: React.Dispatch<React.SetStateAction<variant>>;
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
}>({
  selectedDevice: null,
  loggedInAs: null,
  setSelectedDevice: () => {},
  setLoggedInAs: () => {},
  guidedStep: 1,
  setGuidedStep: () => {},
  devices: [],
  setDevices: () => {},
  variant: "stable",
  setVariant: () => {},
  isPairing: false,
  setIsPairing: () => {},
  waitingToPair: null,
  setWaitingToPair: () => {},
  wirelessPairingState: null,
  setWirelessPairingState: () => {},
  wirelesslyPairedDevices: [],
  setWirelesslyPairedDevices: () => {},
});

export const SideloaderProvider: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => {
  const [selectedDevice, setSelectedDevice] = useState<DeviceInfo | null>(null);
  const [loggedInAs, setLoggedInAs] = useState<AccountInfo | null>(null);
  const [guidedStep, setGuidedStep] = useState<number>(1);
  const [devices, setDevices] = useState<DeviceInfo[]>([]);
  const [variant, setVariant] = useState<variant>("stable");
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
        variant,
        setVariant,
        isPairing,
        setIsPairing,
        waitingToPair,
        setWaitingToPair,
        wirelessPairingState,
        setWirelessPairingState,
        wirelesslyPairedDevices,
        setWirelesslyPairedDevices,
      }}
    >
      {children}
    </SideloaderContext.Provider>
  );
};

export const useSideloader = () => {
  return useContext(SideloaderContext);
};
