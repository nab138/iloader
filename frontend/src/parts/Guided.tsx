import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import Account from "./Account";
import Devices from "./Devices";
import Install from "./Install";
import { useSideloader } from "@/lib/SideloaderContext";
import { useTranslation } from "react-i18next";
import Logs from "./settings/Logs";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { Cog } from "lucide-react";
import Certificates from "./settings/Certificates";
import Pairing from "./settings/Pairing";
import { SettingsFields } from "./Settings";
import { useCallback, useRef, useState } from "react";

function Guided() {
  const { selectedDevice, guidedStep, setGuidedStep, loggedInAs } =
    useSideloader();
  const { t } = useTranslation();
  const installHandler =
    useRef<React.MouseEventHandler<HTMLButtonElement> | null>(null);
  const registerInstallHandler = useCallback(
    (handler: React.MouseEventHandler<HTMLButtonElement> | null) => {
      installHandler.current = handler;
    },
    [],
  );
  const [disabled, setDisabled] = useState<boolean>(false);

  return (
    <Card className="h-full flex flex-col">
      <CardHeader className="shrink-0">
        <CardTitle className="text-xl">{t("next.guided.title")}</CardTitle>
        <CardDescription>{t("next.guided.description")}</CardDescription>
        <div className="mt-6 px-2 md:px-5">
          <div className="relative flex justify-between">
            <div className="absolute top-3.5 left-8 right-8 h-[2px] bg-muted" />
            <div
              className="absolute top-3.5 left-8 h-[2px] bg-primary transition-all duration-500 ease-in-out"
              style={{ width: `calc((100% - 4rem) * ${(guidedStep - 1) / 2})` }}
            />
            {[
              { id: 1, label: t("next.guided.step_1_title") },
              { id: 2, label: t("next.guided.step_2_title") },
              { id: 3, label: t("next.guided.step_3_title") },
            ].map((s) => (
              <div key={s.id} className="flex flex-col items-center w-16 z-10">
                <div
                  className={`w-7 h-7 rounded-full flex items-center justify-center text-sm font-semibold ring-[8px] ring-card transition-colors duration-500 ${
                    guidedStep >= s.id
                      ? "bg-primary text-primary-foreground"
                      : "bg-muted text-muted-foreground"
                  }`}
                >
                  {s.id}
                </div>
                <span
                  className={`text-sm mt-3 text-center whitespace-nowrap transition-colors duration-500 ${
                    guidedStep >= s.id
                      ? "text-foreground font-medium"
                      : "text-muted-foreground"
                  }`}
                >
                  {s.label}
                </span>
              </div>
            ))}
          </div>
        </div>
      </CardHeader>
      <CardContent className="flex-1 min-h-0 overflow-y-auto gap-2 flex flex-col align-start justify-start">
        {guidedStep === 1 && <Devices wizardMode />}
        {guidedStep === 2 && (
          <Account wizardMode progressWizardCallback={() => setGuidedStep(3)} />
        )}
        {guidedStep === 3 && (
          <Install
            wizardMode
            onInstallHandlerChange={registerInstallHandler}
            setDisabled={setDisabled}
          />
        )}
      </CardContent>
      <CardFooter className="shrink-0">
        <div className="flex gap-2 flex-wrap">
          <Dialog>
            <DialogTrigger asChild>
              <Button variant="outline">
                <Cog />
                {t("app.settings")}
              </Button>
            </DialogTrigger>
            <DialogContent className="!max-w-fit">
              <DialogHeader>
                <DialogTitle>{t("app.settings")}</DialogTitle>
                <DialogDescription>
                  {t("next.settings.description")}
                </DialogDescription>
              </DialogHeader>
              <SettingsFields />
              <DialogFooter className="flex gap-2">
                <Certificates />
                <Pairing />
              </DialogFooter>
            </DialogContent>
          </Dialog>
          <Logs />
        </div>
        <div className="ml-auto flex gap-2">
          {guidedStep > 1 && (
            <Button
              onClick={() => setGuidedStep((prev) => Math.max(prev - 1, 1))}
              variant="outline"
            >
              {t("next.guided.back")}
            </Button>
          )}
          {guidedStep < 3 && (
            <Button
              onClick={() => setGuidedStep((prev) => Math.min(prev + 1, 3))}
              disabled={
                !(
                  (guidedStep === 1 && selectedDevice) ||
                  (guidedStep === 2 && loggedInAs)
                )
              }
            >
              {t("next.guided.next")}
            </Button>
          )}
          {guidedStep === 3 && (
            <Button
              onClick={(event) => installHandler.current?.(event)}
              disabled={disabled}
            >
              {t("next.guided.step_3_title")}
            </Button>
          )}
        </div>
      </CardFooter>
    </Card>
  );
}
export default Guided;
