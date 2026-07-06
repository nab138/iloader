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
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useError } from "@/lib/ErrorContext";
import { useSideloader } from "@/lib/SideloaderContext";
import { MonitorSmartphone } from "lucide-react";
import { useCallback, useState } from "react";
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
  const [open, setOpen] = useState<boolean>(false);
  const { selectedDevice } = useSideloader();
  const [confirmExportOpen, setConfirmExportOpen] = useState<boolean>(false);

  const { err } = useError();

  const loadApps = useCallback(async () => {
    setLoading(true);
    let promise = client.installedPairingApps();
    toast.promise(promise, {
      loading: t("pairing.loading_apps"),
      success: t("pairing.apps_loaded_success"),
      error: (e) => err(t("pairing.failed_load_apps"), e),
    });
    promise
      .then((apps) => {
        setApps(apps);
      })
      .catch((err) => {
        console.error("Error fetching certificates:", err);
      })
      .finally(() => {
        setLoading(false);
      });
  }, [client, t]);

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
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="flex w-fit max-w-[calc(100vw-2rem)] flex-col !w-fit !max-w-[calc(100vw-2rem)] sm:!max-w-[calc(100vw-2rem)]">
          <DialogHeader>
            <DialogTitle>{t("pairing.manage")}</DialogTitle>
            <DialogDescription>
              {t("next.settings.pairing_description")}
            </DialogDescription>
          </DialogHeader>
          {loading && <p>{t("pairing.loading_apps")}</p>}
          {!loading && apps.length === 0 && (
            <p>{t("pairing.no_supported_apps_found")}</p>
          )}
          {!loading && apps.length > 0 && (
            <div className="max-w-full overflow-x-auto">
              <table className="w-max border-collapse border border-border text-center whitespace-nowrap">
                <thead>
                  <tr className="border-b border-border">
                    <th className="border-r border-border px-4 py-2">
                      {t("pairing.name")}
                    </th>
                    <th className="border-r border-border px-4 py-2">
                      {t("pairing.bundle_id")}
                    </th>
                    <th className="px-4 py-2">
                      {t("pairing.place_pairing_file")}
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {apps.map((app, i) => (
                    <tr
                      key={app.bundleId}
                      className={
                        "border-b border-border" +
                        (i === apps.length - 1 ? " border-b-0" : "")
                      }
                    >
                      <td className="border-r border-border px-4 py-2">
                        {app.name}
                      </td>
                      <td className="border-r border-border px-4 py-2">
                        {app.bundleId}
                      </td>
                      <td className="border-r border-border px-4 py-2">
                        <Button
                          size="sm"
                          onClick={() => {
                            toast.promise(client.placePairingApp(app), {
                              loading: t("pairing.placing_pairing_file"),
                              success: t("pairing.pairing_file_placed_success"),
                              error: (e) =>
                                err(t("pairing.failed_place_pairing"), e),
                            });
                          }}
                        >
                          {t("pairing.place")}
                        </Button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
          <Button
            onClick={() => {
              let promise = async () => {
                for (const app of apps) {
                  await client.placePairingApp(app);
                }
              };
              toast.promise(promise, {
                loading: t("pairing.placing_pairing_file"),
                success: t("pairing.pairing_file_placed_success"),
                error: (e) => err(t("pairing.failed_place_pairing"), e),
              });
            }}
          >
            {t("pairing.place_all")}
          </Button>
          <Button onClick={loadApps} disabled={loading} variant="outline">
            {t("pairing.refresh_installed_apps")}
          </Button>
          <Button
            variant="outline"
            onClick={() => {
              setConfirmExportOpen(true);
            }}
          >
            {t("pairing.export_not_recommended")}
          </Button>
          <Dialog open={confirmExportOpen}>
            <DialogContent>
              <DialogHeader>
                <DialogTitle>{t("pairing.advanced_export_title")}</DialogTitle>
                <DialogDescription>
                  {t("pairing.advanced_export_message")}
                </DialogDescription>
              </DialogHeader>
              <DialogFooter>
                <Button
                  onClick={() => {
                    toast.error("Not implemented");
                    setConfirmExportOpen(false);
                  }}
                >
                  {t("dialog.confirm")}
                </Button>

                <Button
                  variant="outline"
                  onClick={() => setConfirmExportOpen(false)}
                >
                  {t("dialog.cancel")}
                </Button>
              </DialogFooter>
            </DialogContent>
          </Dialog>

          <Button
            variant="destructive"
            onClick={() =>
              toast.promise(client.deleteStoredPairing(), {
                loading: t("settings.deleting_stored_rppairing"),
                success: t("settings.stored_rppairing_deleted_success"),
                error: (e) =>
                  err(t("settings.failed_delete_stored_rppairing"), e),
              })
            }
          >
            {t("settings.delete_stored_rppairing")}
          </Button>
        </DialogContent>
      </Dialog>
    </>
  );
}

export default Pairing;
