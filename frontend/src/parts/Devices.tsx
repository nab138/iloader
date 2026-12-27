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
import { useCallback, useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { useSideloader } from "@/lib/SideloaderContext";
import { useError } from "@/lib/ErrorContext";
import { ConnectionType, type DeviceInfo } from "@/lib/client";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

function Devices({ wizardMode }: { wizardMode?: boolean }) {
  const {
    selectedDevice,
    setSelectedDevice,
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
  } = useSideloader();
  const { t } = useTranslation();
  const { err, getErrCallback } = useError();

  const checkDevice = useCallback(async () => {
    try {
      const device = await client.get_selected_device();
      setSelectedDevice(device);
    } catch (e) {
      toast.error("Failed to check device: " + e);
      setSelectedDevice(null);
    }
  }, []);

  const refreshDevices = useCallback(
    async (silent?: boolean, minimizedErrors?: boolean) => {
      if (silent) {
        client
          .getDevices()
          .then((response) => {
            setDevices(response);
          })
          .catch((e) => {
            toast.error(err(t("device.unable_load_devices_prefix"), e));
          });
        return;
      }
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
            let localizedStr = t("device.unable_load_devices_prefix");
            if (!minimizedErrors) return { message: err(localizedStr, e) };
            let [msg, showError] = getErrCallback(localizedStr, e);
            return {
              message: msg,
              action: (
                <Button variant={"outline"} onClick={showError}>
                  {t("common.more_details")}
                </Button>
              ),
            };
          },
        })
        .unwrap()
        .then(() => {
          if (!("__TAURI_INTERNALS__" in window)) {
            checkDevice();
            setIsPairing(false);
            setWaitingToPair(null);
          }
        });
    },
    [],
  );

  const selectDevice = useCallback(
    async (device: DeviceInfo) => {
      refreshDevices(true);
      let delay = setTimeout(() => {
        setWaitingToPair(device.name);
        setIsPairing(true);
      }, 300);
      client
        .selectDevice(device)
        .then(() => {
          checkDevice();
        })
        .catch((e) => {
          toast.error(err(t("device.failed_select"), e));
        })
        .finally(() => {
          clearTimeout(delay);
          setIsPairing(false);
          setWaitingToPair(null);
        });
    },
    [refreshDevices, checkDevice],
  );

  const intiateWirelessPairing = useCallback(() => {
    setWirelessPairingState("advertising");
    client
      .initiateWirelessPairing()
      .catch((e) => {
        toast.error(err(t("next.wireless_pairing.failed"), e));
        setWirelessPairingState(null);
      })
      .then((d) => {
        setWirelessPairingState(null);
        if (d) {
          setDevices((prev) => [
            ...prev.filter(
              (dev) =>
                dev.connection_type === ConnectionType.WirelesslyPaired &&
                dev.udid !== d.udid,
            ),
            d,
          ]);
          checkDevice();
        }
      });
  }, []);

  const refreshWirelesslyPairedDevices = useCallback(async () => {
    try {
      const devices = await client.listWirelessDevices();
      setWirelesslyPairedDevices(devices);
      return devices;
    } catch (e) {
      toast.error(
        err(t("next.wireless_pairing.unable_load_devices"), e as any),
      );
    }
    return [];
  }, []);

  useEffect(() => {
    checkDevice();
  }, [checkDevice]);

  const didRefreshDevices = useRef<boolean>(false);
  useEffect(() => {
    if (!didRefreshDevices.current && "__TAURI_INTERNALS__" in window) {
      didRefreshDevices.current = true;
      refreshDevices(false, true);
    }
  }, [refreshDevices]);

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    if (!("__TAURI_INTERNALS__" in window)) {
      client
        .listen<string | null | undefined>("pairing", (e) => {
          setWaitingToPair(e);
          setIsPairing(true);
        })
        .then((unlistenFunc) => {
          unlisten = unlistenFunc;
        });
    }

    return () => {
      if (unlisten) {
        unlisten();
      }
    };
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
      {devices.map((device) => {
        let isSelected =
          device.udid === selectedDevice?.udid &&
          device.connection_type === selectedDevice?.connection_type;
        return (
          <Button
            key={device.udid + device.connection_type}
            variant="outline"
            className={
              "h-auto w-full justify-start p-3" +
              (isSelected ? " border border-primary" : "")
            }
            onClick={async () => {
              if ("__TAURI_INTERNALS__" in window) {
                if (isSelected) {
                  await client.selectDevice(null);
                  checkDevice();
                } else {
                  selectDevice(device);
                  checkDevice();
                }
              }
            }}
          >
            {isSelected && <CheckIcon className="mr-3 h-5 w-5" />}
            <div className="flex flex-col items-start">
              <div className="text-base">{device.name}</div>
              <div className="text-xs font-normal text-muted-foreground">
                {device.udid}
              </div>
            </div>

            <div className="ml-auto flex flex-col items-end text-sm font-normal text-muted-foreground">
              <div>
                {device.version} ({device.build})
              </div>
              <div>{device.connection_type}</div>
            </div>
          </Button>
        );
      })}
    </div>
  );

  let refreshButton = (
    <Button onClick={() => refreshDevices()}>
      <RefreshCw />
      {t(
        "__TAURI_INTERNALS__" in window
          ? "common.refresh"
          : "next.device.web_connect",
      )}
    </Button>
  );

  let wirelessPairingButton = "__TAURI_INTERNALS__" in window && (
    <Button
      variant="outline"
      onClick={async () => {
        let devices = await refreshWirelesslyPairedDevices();
        if (devices.length > 0) {
          setWirelessPairingState("deciding");
        } else {
          intiateWirelessPairing();
        }
      }}
    >
      {t("next.wireless_pairing.button")}
    </Button>
  );

  let dialog = (
    <Dialog open={isPairing}>
      <DialogContent showCloseButton={false}>
        <DialogHeader>
          <DialogTitle>
            {waitingToPair
              ? t("device.pairing_in_progress_header", {
                  device: waitingToPair ?? "Unknown Device",
                })
              : t("next.pairing_in_progress_unknown")}
          </DialogTitle>
          <DialogDescription>
            {t("device.pairing_in_progress_hint")}
          </DialogDescription>
        </DialogHeader>
        <Button
          variant="destructive"
          onClick={async () => {
            await client.cancelPairing();
            setIsPairing(false);
            setWaitingToPair(null);
            setWirelessPairingState(null);
          }}
        >
          {t("common.cancel")}
        </Button>
      </DialogContent>
    </Dialog>
  );

  let wirelessDialog = (
    <Dialog
      onOpenChange={(open) => {
        if (
          !open &&
          (wirelessPairingState === "deciding" ||
            wirelessPairingState === "reconnecting")
        ) {
          setWirelessPairingState(null);
        }
      }}
      open={wirelessPairingState !== null}
    >
      <DialogContent
        showCloseButton={
          wirelessPairingState === "deciding" ||
          wirelessPairingState === "reconnecting"
        }
        className="!max-w-fit md:!max-w-[550px]"
      >
        <DialogHeader>
          <DialogTitle>{t("next.wireless_pairing.title")}</DialogTitle>
          <DialogDescription>
            {wirelessPairingState === "advertising"
              ? t("next.wireless_pairing.instructions")
              : wirelessPairingState === "deciding"
                ? t("next.wireless_pairing.description")
                : wirelessPairingState === "reconnecting"
                  ? t("next.wireless_pairing.reconnect_instructions")
                  : t("next.wireless_pairing.pin")}
          </DialogDescription>
        </DialogHeader>
        <div className="flex justify-center items-center text-2xl font-bold gap-2 flex-wrap">
          {wirelessPairingState === "advertising" ? (
            <>
              <p className="text-lg">{t("next.wireless_pairing.waiting")}</p>
              <RefreshCw className="animate-spin" />
            </>
          ) : wirelessPairingState === "reconnecting" ? (
            <>
              {wirelesslyPairedDevices.map((device) => (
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
                    let promise = client.reconnectWirelessDevice(device);
                    promise;

                    toast.promise(promise, {
                      loading: t("next.wireless_pairing.reconnecting"),
                      success: (d) => {
                        setWirelessPairingState(null);
                        if (d) {
                          setDevices((prev) => [
                            ...prev.filter(
                              (dev) =>
                                dev.connection_type ===
                                  ConnectionType.WirelesslyPaired &&
                                dev.udid !== d.udid,
                            ),
                            d,
                          ]);
                          checkDevice();
                        }
                        return t("next.wireless_pairing.reconnect_success");
                      },
                      error: (e) => {
                        setWirelessPairingState(null);
                        return err(
                          t("next.wireless_pairing.reconnect_failed"),
                          e,
                        );
                      },
                    });
                  }}
                >
                  <div className="flex flex-col items-start">
                    <div className="text-base">{device.name}</div>
                    <div className="text-xs font-normal text-muted-foreground">
                      {device.udid}
                    </div>
                  </div>

                  <div className="ml-auto flex flex-col items-end text-sm font-normal text-muted-foreground">
                    <div>{device.version}</div>
                  </div>
                </Button>
              ))}
            </>
          ) : (
            wirelessPairingState !== "deciding" && wirelessPairingState
          )}
        </div>
        <DialogFooter>
          {(wirelessPairingState === "deciding" ||
            wirelessPairingState === "reconnecting") && (
            <Button
              variant="destructive"
              onClick={async () => {
                setWirelessPairingState(null);
              }}
            >
              {t("common.cancel")}
            </Button>
          )}
          {wirelessPairingState === "deciding" && (
            <Button
              variant="outline"
              onClick={async () => {
                setWirelessPairingState("reconnecting");
              }}
            >
              {t("next.wireless_pairing.reconnect")}
            </Button>
          )}

          {wirelessPairingState === "deciding" && (
            <Button onClick={intiateWirelessPairing}>
              {t("next.wireless_pairing.new")}
            </Button>
          )}

          {wirelessPairingState === "reconnecting" && (
            <Button
              variant="outline"
              onClick={async () => {
                toast.promise(
                  client.resetWirelessPairing().then(() => {
                    setWirelessPairingState("deciding");
                  }),
                  {
                    success: t("next.wireless_pairing.success_reset"),
                    loading: t("next.wrireless_pairing.resetting"),
                    error: (e) =>
                      err(t("next.wireless_pairing.failed_reset"), e),
                  },
                );
              }}
            >
              {t("next.wireless_pairing.reset")}
            </Button>
          )}

          {(wirelessPairingState === "advertising" ||
            (wirelessPairingState !== "reconnecting" &&
              wirelessPairingState !== "deciding")) && (
            <Button
              variant="destructive"
              onClick={async () => {
                await client.cancelPairing();
                setIsPairing(false);
                setWaitingToPair(null);
                setWirelessPairingState(null);
              }}
            >
              {t("common.cancel")}
            </Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );

  if (wizardMode) {
    return (
      <>
        {dialog}
        {wirelessDialog}
        <div className="flex flex-col gap-2">
          <div className="flex flex-col gap-2 flex-1">
            <div>{content}</div>
            <div className="flex justify-center gap-2 flex-wrap">
              {refreshButton} {wirelessPairingButton}
            </div>
          </div>
        </div>
      </>
    );
  }

  return (
    <>
      {dialog}
      {wirelessDialog}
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
        <CardFooter className="flex gap-2 flex-wrap">
          {refreshButton} {wirelessPairingButton}
        </CardFooter>
      </Card>
    </>
  );
}
export default Devices;
