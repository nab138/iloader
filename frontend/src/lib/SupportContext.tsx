import React, { createContext, useContext, useState } from "react";
import { useTranslation } from "react-i18next";
import { type AppError, copyError } from "@/lib/error";
import { useStore } from "./StoreContext";
import { usePlatform } from "./PlatformContext";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import { client } from "@/App";

export const SupportContext = createContext<{
  showSupportDialog: (msg: string, err: AppError) => void;
}>({ showSupportDialog: () => {} });

export const SupportProvider: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => {
  const { t } = useTranslation();
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [anisetteServer] = useStore<string>(
    "newAnisetteServer",
    "mac-ani.jkcoxson.com",
  );
  const { platform } = usePlatform();

  return (
    <SupportContext.Provider
      value={{
        showSupportDialog: (msg: string, err: AppError) => {
          if (typeof err === "string") {
            err = { type: "misc", message: err };
          }
          setMsg(msg);
          setError(err);
          return msg;
        },
      }}
    >
      <Dialog
        open={error !== null || msg !== null}
        onOpenChange={(open) => {
          if (!open) {
            setError(null);
            setMsg(null);
          }
        }}
      >
        <DialogContent className="flex w-fit max-w-[calc(100vw-2rem)] flex-col !w-fit !max-w-[calc(100vw-2rem)] sm:!max-w-[calc(100vw-2rem)]">
          <DialogHeader>
            <DialogTitle className="text-xl">
              {t("next.error.get_support")}
            </DialogTitle>
            <DialogDescription>
              {t("next.error.get_support_description")}
            </DialogDescription>
          </DialogHeader>
          <ul>
            {(
              t("next.error.guidelines", { returnObjects: true }) as string[]
            ).map((guideline: string, index: number) => (
              <li key={index} className="ml-4 list-disc">
                {guideline}
              </li>
            ))}
          </ul>
          <p>{t("next.error.final_get_support")}</p>

          <DialogFooter>
            <Button
              variant={"outline"}
              className="w-fit"
              onClick={() => {
                copyError(error, platform, anisetteServer, t);
                client.openUrl("https://discord.gg/EA6yVgydBz");
              }}
            >
              {t("next.error.discord")}
            </Button>
            <Button
              variant={"outline"}
              className="w-fit"
              onClick={() => {
                copyError(error, platform, anisetteServer, t);
                client.openUrl("https://github.com/nab138/iloader/issues");
              }}
            >
              {t("app.github")}
            </Button>
            <Button
              onClick={() => {
                setError(null);
                setMsg(null);
              }}
            >
              {t("common.dismiss")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
      {children}
    </SupportContext.Provider>
  );
};

export const useSupport = () => {
  return useContext(SupportContext);
};
