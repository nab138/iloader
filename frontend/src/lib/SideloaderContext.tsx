import React, { createContext, useContext, useState } from "react";
import type { AccountInfo, DeviceInfo } from "./client";
import type { variant } from "@/parts/Install";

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
});

export const SideloaderProvider: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => {
  const [selectedDevice, setSelectedDevice] = useState<DeviceInfo | null>(null);
  const [loggedInAs, setLoggedInAs] = useState<AccountInfo | null>(null);
  const [guidedStep, setGuidedStep] = useState<number>(1);
  const [devices, setDevices] = useState<DeviceInfo[]>([]);
  const [variant, setVariant] = useState<variant>("stable");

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
      }}
    >
      {children}
    </SideloaderContext.Provider>
  );
};

export const useSideloader = () => {
  return useContext(SideloaderContext);
};
