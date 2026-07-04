import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import App from "./App.tsx";
import { Toaster } from "@/components/ui/sonner.tsx";
import PlatformGate from "./lib/PlatformGate.tsx";
import { StoreProvider } from "./lib/StoreContext.tsx";
import { LogProvider } from "./lib/LogContext.tsx";
import { OperationProvider } from "./lib/OperationContext.tsx";
import { PlatformProvider } from "./lib/PlatformContext.tsx";
import { SideloaderProvider } from "./lib/SideloaderContext.tsx";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <PlatformGate>
      <PlatformProvider>
        <StoreProvider>
          <LogProvider>
            <OperationProvider>
              <SideloaderProvider>
                <App />
                <Toaster expand position="top-right" />
              </SideloaderProvider>
            </OperationProvider>
          </LogProvider>
        </StoreProvider>
      </PlatformProvider>
    </PlatformGate>
  </StrictMode>,
);
