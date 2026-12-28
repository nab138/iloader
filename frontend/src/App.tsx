import Header from "./parts/Header";
import Devices from "./parts/Devices";
import Account from "./parts/Account";
import Install from "./parts/Install";
import Settings from "./parts/Settings";
import { getClient } from "./lib/client";
import { usePlatform } from "./lib/PlatformContext";
import { Trans } from "react-i18next";
import { useStore } from "./lib/StoreContext";
import Guided from "./parts/Guided";

export const client = await getClient();
await client.init();

function App() {
  const { platform } = usePlatform();
  const [advancedMode] = useStore<boolean>("advanced", false);

  return (
    <div className="flex flex-col h-screen">
      <Header />
      {platform === "web" && (
        <div
          className={
            window.location.hostname === "beta.iloader.app"
              ? "bg-yellow-100 text-yellow-800 p-4"
              : "bg-red-100 text-red-800 p-4"
          }
        >
          <Trans
            i18nKey={
              window.location.hostname === "beta.iloader.app"
                ? "next.web_warnings.official_banner"
                : "next.web_warnings.unofficial_banner"
            }
            components={{
              strong: <strong />,
              url: (
                <span
                  onClick={() => client.openUrl("https://beta.iloader.app")}
                  role="link"
                  className="underline cursor-pointer"
                />
              ),
            }}
            values={{
              address: "beta.iloader.app",
            }}
          />
        </div>
      )}
      {advancedMode ? (
        <>
          <main className="flex gap-5 m-2 mt-3 flex-wrap pb-3">
            <Account />
            <Devices />
            <Install />
            <Settings />
          </main>
        </>
      ) : (
        <div className="flex flex-col flex-1 min-h-0 items-center justify-center">
          <main className="p-2 sm:p-3 md:p-6 max-w-5xl max-h-180 h-full w-full min-h-0">
            <Guided />
          </main>
        </div>
      )}
      {!("__TAURI_INTERNALS__" in window) && (
        <footer className="mt-auto">
          <div className="p-4 text-center text-sm text-muted-foreground flex justify-between">
            <p>
              &copy; {new Date().getFullYear()} iloader™. All rights reserved.
              Official site:{" "}
              <a
                className="underline"
                href="https://iloader.app"
                target="_blank"
                rel="noopener noreferrer"
              >
                https://iloader.app
              </a>
            </p>
            <p>
              iloader™ name, logo, and branding are the property of the project
              maintainers. Unauthorized use or impersonation is prohibited.
            </p>
          </div>
        </footer>
      )}
    </div>
  );
}

export default App;
