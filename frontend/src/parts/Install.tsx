import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslation } from "react-i18next";
import { MonitorDown, MonitorUp, Signature } from "lucide-react";
import {
  exportLiveContainerOperation,
  exportSideStoreOperation,
  installAltStoreOperation,
  installLiveContainerOperation,
  installSideStoreOperation,
  sideloadOperation,
  useOperations,
} from "@/lib/OperationContext";
import { useSideloader } from "@/lib/SideloaderContext";
import { toast } from "sonner";

export type variant =
  | "stable"
  | "nightly"
  | "lcstable"
  | "lcnightly"
  | "altstore";

function Install({ wizardMode }: { wizardMode?: boolean }) {
  const { selectedDevice, loggedInAs, variant, setVariant } = useSideloader();

  const { t } = useTranslation();
  const { startOperation } = useOperations();

  const dropdown = (
    <Field className="w-full">
      <FieldLabel>{t("next.install.variant_description")}</FieldLabel>
      <Select
        value={variant}
        onValueChange={(value) => setVariant(value as variant)}
      >
        <SelectTrigger>
          <SelectValue placeholder="Variant" />
        </SelectTrigger>
        <SelectContent>
          <SelectGroup>
            <SelectItem value="stable">{t("app.sidestore_stable")}</SelectItem>
            <SelectItem value="nightly">
              {t("app.sidestore_nightly")}
            </SelectItem>
            <SelectItem value="lcstable">
              {t("app.livecontainer_sidestore_stable")}
            </SelectItem>
            <SelectItem value="lcnightly">
              {t("app.livecontainer_sidestore_nightly")}
            </SelectItem>
            <SelectItem value="altstore">{t("next.altstore.app")}</SelectItem>
          </SelectGroup>
        </SelectContent>
      </Select>

      <FieldDescription>{t("next.install.variant_hint")}</FieldDescription>
    </Field>
  );

  const buttons = (
    <>
      {!loggedInAs && <p>{t("app.must_be_logged_in")}</p>}
      {!selectedDevice && loggedInAs && <p>{t("app.must_select_device")}</p>}
      <div className={wizardMode ? "flex gap-2 justify-center" : "flex gap-2"}>
        <Button
          disabled={!selectedDevice || !loggedInAs}
          onClick={() => {
            if (variant === "altstore") {
              startOperation(installAltStoreOperation, false, false);
            } else if (variant === "stable" || variant === "nightly") {
              startOperation(
                installSideStoreOperation,
                false,
                variant === "nightly",
              );
            } else {
              startOperation(
                installLiveContainerOperation,
                true,
                variant === "lcnightly",
              );
            }
          }}
        >
          <MonitorDown />
          {t("next.guided.step_3_title")}
        </Button>
        <Button
          disabled={!selectedDevice || !loggedInAs}
          onClick={() => startOperation(sideloadOperation)}
          variant="outline"
        >
          <MonitorUp />
          {t("app.import_ipa")}
        </Button>
        {!wizardMode && (
          <Button
            disabled={!loggedInAs}
            onClick={() => {
              if (variant === "altstore") {
                toast.error("Exporting AltStore is not supported yet.");
                // startOperation(exportAltStoreOperation, false, false);
              } else if (variant === "stable" || variant === "nightly") {
                startOperation(
                  exportSideStoreOperation,
                  false,
                  variant === "nightly",
                );
              } else {
                startOperation(
                  exportLiveContainerOperation,
                  true,
                  variant === "lcnightly",
                );
              }
            }}
            variant="outline"
          >
            <Signature />
            {t("next.install.export_signed")}
          </Button>
        )}
      </div>
    </>
  );
  if (wizardMode) {
    return (
      <div className="flex flex-col items-center">
        <div className="min-w-[min(100%,max(400px,35%))] flex flex-col gap-3">
          {dropdown}
          {buttons}
        </div>
      </div>
    );
  }
  return (
    <Card className="grow flex flex-col min-w-[min(100%,max(400px,35%))]">
      <CardHeader>
        <CardTitle className="text-xl">{t("next.install.title")}</CardTitle>
        <CardDescription>{t("next.install.description")}</CardDescription>
      </CardHeader>
      <CardContent className="h-full">{dropdown}</CardContent>
      <CardFooter className="flex gap-2 flex-col items-start">
        {buttons}
      </CardFooter>
    </Card>
  );
}
export default Install;
