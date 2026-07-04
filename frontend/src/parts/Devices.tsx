import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { client } from "@/App";
import { CheckIcon, RefreshCw, TabletSmartphone } from "lucide-react";
import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useSideloader } from "@/lib/SideloaderContext";

function Devices({ wizardMode }: { wizardMode?: boolean }) {
  const { selectedDevice, setSelectedDevice, devices, setDevices } =
    useSideloader();
  const { t } = useTranslation();

  const checkDevice = async () => {
    try {
      const device = await client.get_selected_device();
      setSelectedDevice(device);
    } catch (e) {
      toast.error("Failed to check device: " + e);
      setSelectedDevice(null);
    }
  };

  useEffect(() => {
    checkDevice();
  }, []);

  let content = (
    <div className="flex flex-col gap-2 flex-1">
      {devices.length === 0 && (
        <div className="text-muted-foreground w-full flex-1 flex p-1 items-center justify-center gap-2 flex-col">
          <div className="flex gap-2 items-center">
            <TabletSmartphone />
            <p className="text-muted-foreground">
              {t("device.no_devices_found")}
            </p>
          </div>
          <p className="text-muted-foreground">
            {t(
              `next.device.${"__TAURI_INTERNALS__" in window ? "desktop" : "web"}_get_started`,
            )}
          </p>
        </div>
      )}
      {devices.map((device) => (
        <Button
          key={device.udid}
          variant="outline"
          className={
            "h-auto w-full justify-start p-3" +
            (device.udid === selectedDevice?.udid
              ? " border border-primary"
              : "")
          }
          onClick={async () => {
            if ("__TAURI_INTERNALS__" in window) {
              await client.selectDevice(device);
              checkDevice();
            }
          }}
        >
          {device.udid === selectedDevice?.udid && (
            <CheckIcon className="mr-3 h-5 w-5" />
          )}
          <div className="flex flex-col items-start">
            <div className="text-base">{device.name}</div>
            <div className="text-xs font-normal text-muted-foreground">
              {device.udid}
            </div>
          </div>

          <div className="ml-auto flex flex-col items-end text-sm font-normal text-muted-foreground">
            <div>{device.version}</div>
            <div>{device.connection_type}</div>
          </div>
        </Button>
      ))}
    </div>
  );

  let refreshButton = (
    <Button
      onClick={async () => {
        toast
          .promise(client.getDevices(), {
            loading: "Getting devices...",
            success: (response) => {
              setDevices(response);
              const len = response.length;
              if (len === 0) {
                return "No devices found";
              } else {
                return "Found " + len + " device" + (len > 1 ? "s" : "");
              }
            },
            error: (e) => {
              console.log(e);
              if (e instanceof Object && "message" in e) {
                return e.message as string;
              } else {
                return "Failed to get devices: " + e;
              }
            },
          })
          .unwrap()
          .then(checkDevice);
      }}
    >
      <RefreshCw />
      {t(
        "__TAURI_INTERNALS__" in window
          ? "common.refresh"
          : "next.device.web_connect",
      )}
    </Button>
  );

  if (wizardMode) {
    return (
      <div className="flex flex-col gap-2">
        <div className="flex flex-col gap-2 flex-1">
          <div>{content}</div>
          <div className="flex justify-center">{refreshButton}</div>
        </div>
      </div>
    );
  }

  return (
    <Card
      className={"grow flex flex-col min-w-[min(100%,max(400px,35%))] flex-2"}
    >
      {!wizardMode && (
        <CardHeader>
          <CardTitle className="text-xl">{t("device.title")}</CardTitle>
          <CardDescription>{t("next.device.description")}</CardDescription>
        </CardHeader>
      )}
      <CardContent className="flex-1 flex flex-col">{content}</CardContent>
      <CardFooter>{refreshButton}</CardFooter>
    </Card>
  );
}
export default Devices;
