import Header from "./parts/Header";
import Devices from "./parts/Devices";
import Account from "./parts/Account";
import Install from "./parts/Install";
import Settings from "./parts/Settings";
import { getClient } from "./lib/client";
import { usePlatform } from "./lib/PlatformContext";
import { Trans } from "react-i18next";

export const client = await getClient();
await client.init();

function App() {
  const { platform } = usePlatform();
  return (
    <>
      <Header />
      {platform === "web" && (
        <div
          className={
            window.location.hostname !== "iloader.app"
              ? "bg-yellow-100 text-yellow-800 p-4"
              : "bg-red-100 text-red-800 p-4"
          }
        >
          <Trans
            i18nKey={
              window.location.hostname !== "iloader.app"
                ? "next.web_warnings.official_banner"
                : "next.web_warnings.unofficial_banner"
            }
            components={{
              strong: <strong />,
              url: (
                <span
                  onClick={() => client.openUrl("https://iloader.app")}
                  role="link"
                  className="underline cursor-pointer"
                />
              ),
            }}
            values={{
              address: "iloader.app",
            }}
          />
        </div>
      )}
      <main className="flex gap-5 m-2 mt-3 flex-wrap pb-3">
        <Account />
        <Devices />
        <Install />
        <Settings />
      </main>
    </>
  );
}

export default App;
