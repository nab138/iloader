import { Button, buttonVariants } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslation } from "react-i18next";
import { SquareArrowDownEnter } from "lucide-react";
import {
  exportOperation,
  importOperation,
  sideloadNoPairingOperation,
  sideloadWithPairingOperation,
  useOperations,
} from "@/lib/OperationContext";
import { apps } from "@/lib/apps";
import { useState } from "react";
import { useSideloader } from "@/lib/SideloaderContext";
import { toast } from "sonner";

function Install({ wizardMode }: { wizardMode?: boolean }) {
  const { selectedDevice, loggedInAs, jailbreakInfo, jailbreakApp } =
    useSideloader();

  const { t } = useTranslation();
  const { startOperation } = useOperations();

  const [variantOverrides, setVariantOverrides] = useState<
    Record<string, string>
  >({});

  const content = (
    <div className="@container flex flex-col min-h-full flex-1 w-full">
      <div className="flex flex-col @min-[720px]:flex-row">
        <section className="p-6 border-b @min-[720px]:flex-1">
          <h3>Available Apps</h3>
          <div className="mt-2 flex flex-wrap gap-2 w-full">
            {apps.map((app) => (
              <div
                key={app.name}
                className={buttonVariants({
                  variant: "outline",
                  className: "h-auto p-2 flex flex-wrap gap-2 max-w-full",
                })}
              >
                <Button
                  // disabled={!selectedDevice || !loggedInAs}
                  variant="ghost"
                  className="h-auto min-w-0 flex-1 justify-start gap-2 p-0"
                  onClick={(e) => {
                    const variantName =
                      variantOverrides[app.name] || app.variants[0].name;
                    const variant = app.variants.find(
                      (v) => v.name === variantName,
                    );
                    if (!variant) {
                      toast.error(
                        `Variant ${variantName} not found for app ${app.name}`,
                      );
                      return;
                    }
                    startOperation(
                      e.shiftKey && e.ctrlKey
                        ? exportOperation
                        : app.placePairing
                          ? sideloadWithPairingOperation
                          : sideloadNoPairingOperation,
                      app.name,
                      variant.downloadUrl ?? variant.altSourceUrl,
                      variant.altSourceUrl !== undefined,
                      app.successMessageKey,
                    );
                  }}
                >
                  {app.iconUrl && (
                    <img
                      src={app.iconUrl}
                      className="w-10 h-10 rounded-[22.37%] [corner-shape:squircle]"
                    />
                  )}
                  <p className="text-base truncate">{app.name}</p>
                </Button>
                {app.variants.length > 1 && (
                  <Select
                    value={variantOverrides[app.name] || app.variants[0].name}
                    onValueChange={(value) => {
                      setVariantOverrides((current) => ({
                        ...current,
                        [app.name]: value,
                      }));
                    }}
                  >
                    <SelectTrigger className="shrink-0">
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
              </div>
            ))}
          </div>
        </section>
        {jailbreakInfo && jailbreakApp && (
          <section className="p-6 border-b @min-[720px]:flex-1 @min-[720px]:border-l">
            <div>
              <h3>Reccomended Jailbreak</h3>
              <div className="mt-2">
                <Button
                  variant="outline"
                  className="h-auto p-2 flex flex-wrap gap-2 max-w-full"
                >
                  {jailbreakInfo.info.icon && (
                    <img
                      src={"https://ios.cfw.guide/" + jailbreakInfo.info.icon}
                      className="w-10 h-10 rounded-[22.37%] [corner-shape:squircle]"
                    />
                  )}
                  <p className="text-base truncate">{jailbreakInfo.name}</p>
                </Button>
              </div>
            </div>
          </section>
        )}
      </div>
      <section className="pt-4 flex-1 flex flex-col">
        <Button
          className="w-full h-auto flex-1 flex justify-center align-center flex-col p-2"
          variant="ghost"
          onClick={() => {
            startOperation(importOperation, ".IPA");
          }}
        >
          <SquareArrowDownEnter className="size-6 lg:size-10" />
          <p className="text-base lg:text-lg">Or, Import .IPA</p>
        </Button>
      </section>
    </div>
  );

  if (wizardMode) {
    return (
      <div className="flex flex-col items-center h-full min-h-0 w-full overflow-y-auto">
        <div className="min-w-[min(100%,max(400px,35%))] flex flex-col gap-3 min-h-full w-full">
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
