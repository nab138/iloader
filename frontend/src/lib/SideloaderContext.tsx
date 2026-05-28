import React, { createContext, useContext, useState } from "react";
import type { AccountInfo, DeviceInfo } from "./client";

export const SideloaderContext = createContext<{
    selectedDevice: DeviceInfo | null,
    setSelectedDevice: React.Dispatch<React.SetStateAction<DeviceInfo | null>>,
    loggedInAs: AccountInfo | null,
    setLoggedInAs: React.Dispatch<React.SetStateAction<AccountInfo | null>>,
}>({ selectedDevice: null, loggedInAs: null, setSelectedDevice: () => { }, setLoggedInAs: () => { } });

export const SideloaderProvider: React.FC<{ children: React.ReactNode }> = ({
    children,
}) => {
    const [selectedDevice, setSelectedDevice] = useState<DeviceInfo | null>(null);
    const [loggedInAs, setLoggedInAs] = useState<AccountInfo | null>(null);

    return (
        <SideloaderContext.Provider
            value={{
                selectedDevice,
                setSelectedDevice,
                loggedInAs,
                setLoggedInAs,
            }}
        >
            {children}
        </SideloaderContext.Provider>
    );
};

export const useSideloader = () => {
    return useContext(SideloaderContext);
};
