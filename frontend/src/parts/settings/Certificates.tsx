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
import { TicketCheck } from "lucide-react";
import { useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

function Certificates() {
  const { t } = useTranslation();
  const [certificates, setCertificates] = useState<Certificate[]>([]);
  const [loading, setLoading] = useState(false);
  const { err } = useError();
  const { loggedInAs } = useSideloader();
  const [open, setOpen] = useState(false);

  const fetchCertificates = useCallback(async () => {
    setLoading(true);
    let promise = client.getCertificates();
    toast.promise(promise, {
      loading: t("certificates.loading"),
      success: t("certificates.loaded_success"),
      error: (e) => err(t("certificates.failed_load"), e),
    });
    promise
      .then((certs) => {
        setCertificates(certs);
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
          if (loggedInAs) {
            setOpen(true);
            fetchCertificates();
          } else toast.error(t("app.must_be_logged_in"));
        }}
      >
        <TicketCheck />
        {t("certificates.manage")}
      </Button>
      <Dialog
        open={open}
        onOpenChange={(isOpen) => {
          setOpen(isOpen);
        }}
      >
        <DialogContent className="flex w-fit max-w-[calc(100vw-2rem)] flex-col !w-fit !max-w-[calc(100vw-2rem)] sm:!max-w-[calc(100vw-2rem)]">
          <DialogHeader>
            <DialogTitle>{t("certificates.manage")}</DialogTitle>
            <DialogDescription>
              {t("next.settings.certificates_description")}
            </DialogDescription>
          </DialogHeader>
          {loading && <p>{t("certificates.loading")}</p>}
          {!loading && certificates.length === 0 && (
            <p>{t("certificates.none_found")}</p>
          )}
          {!loading && certificates.length > 0 && (
            <div className="max-w-full overflow-x-auto">
              <table className="w-max border-collapse border border-border text-center whitespace-nowrap">
                <thead>
                  <tr className="border-b border-border">
                    <th className="border-r border-border px-4 py-2">
                      {t("certificates.revoke")}
                    </th>
                    <th className="border-r border-border px-4 py-2">
                      {t("certificates.name")}
                    </th>
                    <th className="border-r border-border px-4 py-2">
                      {t("certificates.machine_name")}
                    </th>
                    <th className="border-r border-border px-4 py-2">
                      {t("certificates.serial_number")}
                    </th>
                    <th className="px-4 py-2">
                      {t("certificates.machine_id")}
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {certificates.map((cert, i) => (
                    <tr
                      key={cert.certificate_id}
                      className={
                        "border-b border-border" +
                        (i === certificates.length - 1 ? " border-b-0" : "")
                      }
                    >
                      <td className="border-r border-border px-4 py-2">
                        <Button
                          variant="destructive"
                          size="sm"
                          onClick={() => {
                            if (!cert.serial_number) {
                              toast.error(t("certificates.failed_revoke"));
                              return;
                            }
                            let promise = client.revokeCertificate(
                              cert.serial_number,
                            );
                            toast.promise(promise, {
                              loading: t("certificates.revoking"),
                              success: t("certificates.revoked_success"),
                              error: (e) =>
                                err(t("certificates.failed_revoke"), e),
                            });
                            promise
                              .then(() => {
                                fetchCertificates();
                              })
                              .catch((err) => {
                                console.error(
                                  "Error revoking certificate:",
                                  err,
                                );
                              });
                          }}
                        >
                          {t("certificates.revoke")}
                        </Button>
                      </td>
                      <td className="border-r border-border px-4 py-2">
                        {cert.name}
                      </td>
                      <td className="border-r border-border px-4 py-2">
                        {cert.machine_name}
                      </td>

                      <td className="border-r border-border px-4 py-2">
                        {cert.serial_number}
                      </td>
                      <td className="px-4 py-2">{cert.machine_id}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
          <Button className="w-fit ml-auto mt-1" onClick={fetchCertificates}>
            Reload
          </Button>
        </DialogContent>
      </Dialog>
    </>
  );
}

export default Certificates;
