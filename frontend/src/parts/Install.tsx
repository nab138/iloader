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
import { ExternalLinkIcon, SquareArrowDownEnter } from "lucide-react";
import {
  exportOperation,
  importOperation,
  sideloadNoPairingOperation,
  sideloadWithPairingOperation,
  useOperations,
} from "@/lib/OperationContext";
import { apps, type App } from "@/lib/apps";
import { useEffect, useState } from "react";
import { useSideloader } from "@/lib/SideloaderContext";
import { toast } from "sonner";
import { client } from "@/App";

function Install({ wizardMode }: { wizardMode?: boolean }) {
  const { selectedDevice, loggedInAs, jailbreakInfo, jailbreakApp } =
    useSideloader();

  const { t } = useTranslation();
  const { startOperation } = useOperations();

  const [variantOverrides, setVariantOverrides] = useState<
    Record<string, string>
  >({});

  const [appsToShow, setAppsToShow] = useState(apps);
  useEffect(() => {
    setAppsToShow(
      apps.filter(
        (app) =>
          !selectedDevice ||
          !isIosVersionBelow("14.1.1", app.minVersion ?? "0.0"),
      ),
    );
  }, [selectedDevice, apps]);

  const content = (
    <div className="@container flex flex-col min-h-full flex-1 grow w-full">
      <div className="flex flex-col @min-[720px]:flex-row">
        {appsToShow.length > 0 && (
          <section className="p-6 border-b @min-[720px]:flex-1">
            <h3 className="font-bold text-2xl mb-">Available Apps</h3>
            <div className="mt-2 flex flex-wrap gap-2 w-full">
              {appsToShow.map((app) => (
                <div
                  key={app.name}
                  className={buttonVariants({
                    variant: "outline",
                    className: "h-auto p-2 flex flex-wrap gap-2 max-w-full",
                  })}
                >
                  <Button
                    disabled={!selectedDevice || !loggedInAs}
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
        )}
        {jailbreakInfo && (
          <section
            className={
              "p-6 border-b @min-[720px]:flex-1" +
              (appsToShow.length === 0 ? "" : " @min-[720px]:border-l")
            }
          >
            <h2 className="text-2xl font-bold mb-2">Install Jailbreak</h2>
            <p className="mb-2">
              A sideloadable jailbreak is compatible with your device. Visit the{" "}
              <a
                onClick={(e) => {
                  e.preventDefault();
                  client.openUrl("https://ios.cfw.guide");
                }}
                className="text-blue-500 hover:underline"
              >
                iOS CFW Guide
              </a>{" "}
              for more information.
            </p>
            <div className="flex flex-wrap gap-2 w-full">
              {jailbreakApp && (
                <div>
                  <h3 className="font-bold text-md">Recommended</h3>
                  <div className="my-2 flex gap-2 items-start">
                    <Button
                      disabled={!selectedDevice || !loggedInAs}
                      variant="outline"
                      onClick={(e) => {
                        startOperation(
                          e.shiftKey && e.ctrlKey
                            ? exportOperation
                            : sideloadNoPairingOperation,
                          jailbreakApp.name,
                          jailbreakApp.downloadUrl,
                          false,
                        );
                      }}
                      className="h-auto p-2 flex flex-wrap gap-2 max-w-full"
                    >
                      {jailbreakInfo.info.icon ||
                        (jailbreakApp?.iconOverride && (
                          <img
                            src={
                              jailbreakInfo.info.icon
                                ? "https://ios.cfw.guide/" +
                                  jailbreakInfo.info.icon
                                : jailbreakApp?.iconOverride
                            }
                            className="w-10 h-10 rounded-[22.37%] [corner-shape:squircle]"
                          />
                        ))}
                      <p className="text-base truncate">{jailbreakInfo.name}</p>
                    </Button>
                  </div>
                </div>
              )}
              {/* {jailbreakInfo.info.guide && (
                <div>
                  <h3 className="font-bold text-md">Guides</h3>
                  <div className="mt-2 flex gap-2 items-start flex-wrap">
                    {jailbreakInfo.info.guide.map((g) => (
                      <Button
                        key={g.url}
                        variant="outline"
                        className="h-auto p-2 flex flex-wrap gap-2 max-w-full"
                        onClick={() => {
                          console.log(jailbreakInfo.info.guide);
                          client.openUrl("https://ios.cfw.guide" + g.url);
                        }}
                      >
                        <div className="flex flex-col items-start gap-1 max-w-[calc(100%-1rem)]">
                          <p className="truncate">{g.name}</p>
                          <p className="text-xs text-muted-foreground">
                            {g.text}
                          </p>
                        </div>
                        <ExternalLinkIcon className="size-5" />
                      </Button>
                    ))}
                  </div>
                </div>
              )} */}
            </div>
          </section>
        )}
      </div>
      <section className="pt-4 flex-1 flex flex-col">
        <Button
          disabled={!selectedDevice || !loggedInAs}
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

function isIosVersionBelow(version: string, target: string): boolean {
  const [major, minor] = version.split(".").map(Number);
  const [target_major, target_minor] = target.split(".").map(Number);
  return (
    major < target_major || (major === target_major && minor < target_minor)
  );
}
