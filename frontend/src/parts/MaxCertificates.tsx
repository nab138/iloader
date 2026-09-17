import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { createContext, useContext, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { Certificate } from "./settings/Certificates";
import { Button } from "@/components/ui/button";
import { CheckIcon } from "lucide-react";

export const MaxCertsContext = createContext<{
  trigger: (certs: Certificate[]) => Promise<string[] | null>;
}>({
  trigger: async () => null,
});

export const MaxCertsProvider: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => {
  const [certs, setCerts] = useState<Certificate[]>([]);
  const resolvePromiseRef = useRef<((value: string[] | null) => void) | null>(
    null,
  );

  return (
    <MaxCertsContext.Provider
      value={{
        trigger: (certs) => {
          setCerts(certs);
          return new Promise((resolve) => {
            resolvePromiseRef.current = (value: string[] | null) => {
              setCerts([]);
              resolve(value);
              resolvePromiseRef.current = null;
            };
          });
        },
      }}
    >
      {resolvePromiseRef.current != null && (
        <MaxCertsView resolvePromiseRef={resolvePromiseRef} certs={certs} />
      )}
      {children}
    </MaxCertsContext.Provider>
  );
};

export const useMaxCerts = () => {
  return useContext(MaxCertsContext);
};

function MaxCertsView({
  resolvePromiseRef,
  certs,
}: {
  resolvePromiseRef: React.RefObject<((value: string[] | null) => void) | null>;
  certs: Certificate[];
}) {
  const [selectedCerts, setSelectedCerts] = useState<(string | undefined)[]>(
    certs.map((c) => c.serial_number),
  );
  const [selectOpen, setSelectOpen] = useState<boolean>(false);
  const { t } = useTranslation();

  useEffect(() => {
    setSelectedCerts(certs.map((c) => c.serial_number));
  }, [certs]);

  return (
    <Dialog open={certs.length > 0}>
      <DialogContent showCloseButton={false} className="!max-w-fit">
        <DialogHeader>
          <DialogTitle className="text-xl">
            {t("apple_id.max_certs_title")}
          </DialogTitle>
          <DialogDescription className="text-base">
            {t("next.apple_id.max_certs_desc")}
          </DialogDescription>
          <DialogDescription className="text-base text-orange-500">
            {t("next.apple_id.max_certs_warning")}
          </DialogDescription>
        </DialogHeader>
        {selectOpen &&
          certs.map((cert) => (
            <Button
              key={cert.serial_number}
              variant="outline"
              className={
                "h-auto w-full justify-start p-3" +
                (selectedCerts.includes(cert.serial_number)
                  ? " border border-primary"
                  : "")
              }
              onClick={async () => {
                if ("__TAURI_INTERNALS__" in window) {
                  setSelectedCerts((prev) => {
                    if (prev.includes(cert.serial_number)) {
                      return prev.filter((sn) => sn !== cert.serial_number);
                    } else {
                      return [...prev, cert.serial_number];
                    }
                  });
                }
              }}
            >
              {selectedCerts.includes(cert.serial_number) && (
                <CheckIcon className="mr-3 h-5 w-5" />
              )}
              <div className="flex flex-col items-start">
                <div className="text-base">{cert.name}</div>
                <div className="text-xs font-normal text-muted-foreground">
                  {cert.serial_number}
                </div>
              </div>

              <div className="ml-auto flex flex-col items-end text-sm font-normal text-muted-foreground">
                <div>{cert.machine_name}</div>
                <div>{cert.machine_id}</div>
              </div>
            </Button>
          ))}
        <p
          className="cursor-pointer text-sm text-primary underline"
          onClick={() => setSelectOpen(!selectOpen)}
        >
          {selectOpen
            ? t("apple_id.hide_certificate_list")
            : t("next.apple_id.choose_what_to_revoke")}
        </p>
        <DialogFooter>
          <Button
            onClick={() => resolvePromiseRef.current?.(null)}
            variant="outline"
          >
            {t("common.cancel")}
          </Button>
          <Button
            onClick={() =>
              resolvePromiseRef.current?.(
                selectedCerts.filter((sn) => sn !== undefined) as string[],
              )
            }
          >
            {t("apple_id.continue")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
