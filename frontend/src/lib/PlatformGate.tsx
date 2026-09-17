import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { client } from "../App";
import Header from "../parts/Header";
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { Field, FieldGroup, FieldSet } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { useTranslation } from "react-i18next";

function PlatformGate({ children }: { children: React.ReactNode }) {
  const { t } = useTranslation();
  if ("__TAURI_INTERNALS__" in window) {
    return children;
  }
  let windows = navigator.userAgent.includes("Windows");
  let webusb = "usb" in navigator;

  const [warningOpen, setWarningOpen] = useState<boolean>(false);
  const [certification, setCertification] = useState<string>("");
  const [bypass, setBypass] = useState<boolean>(false);

  useEffect(() => {
    const acknowledged = localStorage.getItem("web_warning_acknowledged");
    if (!acknowledged) {
      setWarningOpen(true);
    } else {
      setWarningOpen(false);
    }
  }, []);

  // windows = false;
  // webusb = true;
  if ((!webusb || windows) && !bypass) {
    return (
      <>
        <Header />
        <main>
          <div className="flex flex-col items-center justify-center gap-4 p-4 text-center mt-10 max-w-[70%] mx-auto">
            <h1 className="text-2xl font-bold">
              {windows
                ? t("next.incompatibility.windows_title")
                : t("next.incompatibility.browser_title")}
            </h1>
            <p>
              {windows
                ? t("next.incompatibility.windows_message")
                : t("next.incompatibility.browser_message")}
            </p>
            <p>
              {windows
                ? t("next.incompatibility.windows_message_2")
                : t("next.incompatibility.browser_message_2")}
            </p>
            <Button
              onClick={() =>
                client.openUrl(
                  "https://github.com/nab138/iloader-next/releases",
                )
              }
            >
              {t("next.incompatibility.download_desktop")}
            </Button>
            <Dialog>
              <DialogTrigger className="bg-transparent text-gray-500 underline hover:bg-transparent">
                {t("next.incompatibility.continue_button")}
              </DialogTrigger>
              <DialogContent>
                <DialogHeader>
                  <DialogTitle>
                    {windows
                      ? t("next.incompatibility.windows_title")
                      : t("next.incompatibility.browser_title")}
                  </DialogTitle>
                  <DialogDescription>
                    {t("next.incompatibility.continue_description")}
                  </DialogDescription>
                </DialogHeader>
                <DialogFooter>
                  <DialogClose asChild>
                    <Button>{t("common.cancel")}</Button>
                  </DialogClose>
                  <Button variant="outline" onClick={() => setBypass(true)}>
                    {t("apple_id.continue")}
                  </Button>
                </DialogFooter>
              </DialogContent>
            </Dialog>
          </div>
        </main>
      </>
    );
  }

  const getWarnings = () => {
    const rawWarnings = t("next.web_warnings.general.notices", {
      returnObjects: true,
    }) as unknown;

    if (!Array.isArray(rawWarnings)) {
      return [];
    }

    return rawWarnings as string[];
  };

  return (
    <>
      <Dialog
        open={warningOpen}
        onOpenChange={(open) => {
          if (open) setWarningOpen(open);
        }}
      >
        <DialogContent showCloseButton={false} className="sm:max-w-lg">
          <form
            onSubmit={(e) => {
              e.preventDefault();
              setWarningOpen(false);
              localStorage.setItem("web_warning_acknowledged", "true");
            }}
          >
            <DialogHeader>
              <DialogTitle>{t("next.web_warnings.general.title")}</DialogTitle>
              <DialogDescription>
                {t("next.web_warnings.general.description")}
              </DialogDescription>
              <ul className="list-disc ml-6  text-left text-muted-foreground">
                {getWarnings().map((notice, index) => (
                  <li key={index}>{notice}</li>
                ))}
              </ul>
              <DialogDescription>
                {t("next.web_warnings.general.pledge_prompt")}
              </DialogDescription>
            </DialogHeader>
            <FieldSet className="mb-4 mt-3">
              <FieldGroup>
                <Field>
                  <Input
                    placeholder={t(
                      "next.web_warnings.general.pledge_placeholder",
                    )}
                    type="text"
                    required
                    autoFocus
                    value={certification}
                    onChange={(e) => setCertification(e.target.value)}
                  />
                </Field>
              </FieldGroup>
            </FieldSet>
            <DialogFooter>
              <Field>
                <Button
                  type="submit"
                  disabled={
                    certification != t("next.web_warnings.general.pledge")
                  }
                  variant="destructive"
                >
                  {t("apple_id.continue")}
                </Button>
              </Field>
              <Button
                onClick={() =>
                  client.openUrl(
                    "https://github.com/nab138/iloader-next/releases",
                  )
                }
              >
                {t("next.incompatibility.download_desktop")}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {children}
    </>
  );
}

export default PlatformGate;
