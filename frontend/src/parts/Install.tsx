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
import { SquareArrowDownEnter } from "lucide-react";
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
import { apps } from "@/lib/apps";
import { useState } from "react";

export type variant =
  | "stable"
  | "nightly"
  | "lcstable"
  | "lcnightly"
  | "altstore";

function Install({ wizardMode }: { wizardMode?: boolean }) {
  // const { selectedDevice, loggedInAs, variant, setVariant } = useSideloader();

  const { t } = useTranslation();
  const { startOperation } = useOperations();

  const [variantOverrides, setVariantOverrides] = useState<
    Record<string, variant>
  >({});

  const content = (
    <div className={"@container flex flex-wrap h-full w-full"}>
      <section className="p-6 border-b @min-[720px]:border-r overflow-y-auto flex-1 min-w-[max(49%,360px)]">
        <h3>Available Apps</h3>
        <div className="mt-2 flex flex-wrap gap-2 w-full">
          {apps.map((app) => (
            <Button
              variant="outline"
              className="h-auto p-2 flex flex-wrap gap-2 max-w-full"
            >
              {app.iconUrl && (
                <img
                  src={app.iconUrl}
                  className="w-10 h-10 rounded-[22.37%] [corner-shape:squircle]"
                />
              )}
              <p className="text-base truncate">{app.name}</p>
              {app.variants.length > 1 && (
                <Select
                  value={variantOverrides[app.name] || app.variants[0].name}
                  onValueChange={(value) => {
                    setVariantOverrides((current) => ({
                      ...current,
                      [app.name]: value as variant,
                    }));
                  }}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {app.variants.map((variant) => (
                      <SelectItem key={variant.name} value={variant.name}>
                        {variant.name}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            </Button>
          ))}
        </div>
      </section>
      <section className="p-6 border-b overflow-y-auto flex-1 min-w-[max(49%,360px)]">
        <h3>Jailbreak</h3>
      </section>
      <section className="md:col-span-2 flex-2 min-w-[90%] pt-4">
        <Button
          className="w-full h-full flex justify-center align-center flex-col p-2"
          variant="ghost"
        >
          <SquareArrowDownEnter className="size-10" />
          <p className="text-lg">Or, Import .IPA</p>
        </Button>
      </section>
    </div>
  );

  if (wizardMode) {
    return (
      <div className="flex flex-col items-center h-full">
        <div className="min-w-[min(100%,max(400px,35%))] flex flex-col gap-3 h-full w-full">
          {content}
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
      <CardContent className="h-full">{content}</CardContent>
    </Card>
  );
}
export default Install;
