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
import { ErrorProvider } from "./lib/ErrorContext.tsx";
import { MaxCertsProvider } from "./parts/MaxCertificates.tsx";
import { TooltipProvider } from "./components/ui/tooltip.tsx";
import { SupportProvider } from "./lib/SupportContext.tsx";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <PlatformGate>
      <PlatformProvider>
        <StoreProvider>
          <LogProvider>
            <OperationProvider>
              <SideloaderProvider>
                <SupportProvider>
                  <ErrorProvider>
                    <MaxCertsProvider>
                      <TooltipProvider>
                        <App />
                        <Toaster expand position="bottom-left" />
                      </TooltipProvider>
                    </MaxCertsProvider>
                  </ErrorProvider>
                </SupportProvider>
              </SideloaderProvider>
            </OperationProvider>
          </LogProvider>
        </StoreProvider>
      </PlatformProvider>
    </PlatformGate>
  </StrictMode>,
);
