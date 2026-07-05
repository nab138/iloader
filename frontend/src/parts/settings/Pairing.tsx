export type Certificate = {
  name: string | undefined;
  certificate_id: string | undefined;
  serial_number: string | undefined;
  machine_name: string | undefined;
  machine_id: string | undefined;
};

import { client } from "@/App";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useError } from "@/lib/ErrorContext";
import { useSideloader } from "@/lib/SideloaderContext";
import { MonitorSmartphone } from "lucide-react";
import { useCallback, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

export type PairingAppInfo = {
  name: string;
  bundleId: string;
  path: string;
};

function Pairing() {
  const { t } = useTranslation();
  const [apps, setApps] = useState<PairingAppInfo[]>([]);

  const [loading, setLoading] = useState<boolean>(false);
  const [failed, setFailed] = useState<boolean>(false);
  const [open, setOpen] = useState<boolean>(false);
  const loadingRef = useRef<boolean>(false);
  const { selectedDevice } = useSideloader();

  const { err } = useError();

  const loadApps = useCallback(async () => {
    if (loadingRef.current) return;
    const promise = async () => {
      loadingRef.current = true;
      setLoading(true);
      try {
        let list = await client.installedPairingApps();
        setApps(list);
      } catch (e) {
        setFailed(true);
        throw e;
      } finally {
        setFailed(false);
        setLoading(false);
        loadingRef.current = false;
      }
    };
    toast.promise(promise, {
      loading: t("pairing.loading_apps"),
      success: t("pairing.apps_loaded_success"),
      error: (e) => err(t("pairing.failed_load_apps"), e),
    });
  }, [setApps, t]);

  return (
    <>
      <Button
        variant="outline"
        onClick={() => {
          if (selectedDevice) {
            setOpen(true);
            loadApps();
          } else toast.error(t("app.must_select_device"));
        }}
      >
        <MonitorSmartphone />
        {t("pairing.manage")}
      </Button>
      <Dialog
        open={open}
        onOpenChange={(isOpen) => {
          setOpen(isOpen);
        }}
      >
        <DialogContent className="flex w-fit max-w-[calc(100vw-2rem)] flex-col !w-fit !max-w-[calc(100vw-2rem)] sm:!max-w-[calc(100vw-2rem)]">
          <DialogHeader>
            <DialogTitle>{t("pairing.manage")}</DialogTitle>
            <DialogDescription>
              {t("next.settings.pairing_description")}
            </DialogDescription>
          </DialogHeader>
        </DialogContent>
      </Dialog>
    </>
  );
}

export default Pairing;
