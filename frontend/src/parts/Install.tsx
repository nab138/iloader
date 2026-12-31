import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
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
import { Trans, useTranslation } from "react-i18next";
import { ExternalLinkIcon, SquareArrowDownEnter } from "lucide-react";
import {
  exportOperation,
  importOperation,
  sideloadNoPairingOperation,
  sideloadWithPairingOperation,
  useOperations,
} from "@/lib/OperationContext";
import { apps, type App } from "@/lib/apps";
import { useCallback, useEffect, useRef, useState } from "react";
import { useSideloader } from "@/lib/SideloaderContext";
import { toast } from "sonner";
import { client } from "@/App";
import { type JailbreakApp } from "@/lib/jailbreak";
import { cn, isIosVersionBelow } from "@/lib/utils";

const selectedStyling =
  " border-1 border-primary/60 bg-primary/10 hover:bg-primary/15 active:bg-primary/20 dark:bg-primary/10 dark:hover:bg-primary/15 dark:active:bg-primary/20";
const selectedCardStyling =
  "border-1 border-primary/80 bg-primary/15 hover:bg-primary/20 active:bg-primary/25 dark:border-primary/80 dark:bg-primary/15 dark:hover:bg-primary/20 dark:active:bg-primary/25";

function CfwGuideButton({ children }: { children?: React.ReactNode }) {
  return (
    <Button
      variant="link"
      className="p-0 m-0 h-fit w-fit align-baseline border-none border-0 box-content relative top-[0.5px]"
      onClick={(e) => {
        e.preventDefault();
        client.openUrl("https://ios.cfw.guide");
      }}
    >
      {children}
    </Button>
  );
}

function Install({
  wizardMode,
  onInstallHandlerChange,
  setDisabled,
}: {
  wizardMode?: boolean;
  onInstallHandlerChange?: (
    handler: React.MouseEventHandler<HTMLButtonElement> | null,
  ) => void;
  setDisabled?: (value: boolean) => void;
}) {
  const {
    selectedDevice,
    loggedInAs,
    jailbreakInfo,
    jailbreakApp,
    trollstoreMatch,
  } = useSideloader();

  const installArea = useRef<HTMLDivElement>(null);
  const [hoveringFile, setHoveringFile] = useState<string | null>(null);

  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) {
      return;
    }

    const getCurrentWebview = import("@tauri-apps/api/webview").then(
      (mod) => mod.getCurrentWebview,
    );
    let unlisten: (() => void) | undefined;
    let disposed = false;

    void getCurrentWebview
      .then((getCurrentWebview) =>
        getCurrentWebview().onDragDropEvent((event) => {
          if (event.payload.type === "over") return;
          if (event.payload.type === "leave") {
            setHoveringFile(null);
            return;
          }
          if (event.payload.paths.length === 0) return;
          if (!event.payload.paths[0].endsWith(".ipa")) return;
          if (event.payload.type === "enter") {
            setHoveringFile(event.payload.paths[0]);
          } else if (event.payload.type === "drop") {
            if (installArea.current) {
              const rect = installArea.current.getBoundingClientRect();
              const x = event.payload.position.x;
              const y = event.payload.position.y;
              if (
                x >= rect.left &&
                x <= rect.right &&
                y >= rect.top &&
                y <= rect.bottom
              ) {
                setHoveringFile(null);
                let name = event.payload.paths[0]
                  .split("/")
                  .pop()
                  ?.split("\\")
                  .pop();
                setImportedApp([name ?? "Unknown", event.payload.paths[0]]);
                setSelectedApp(null);
                setSelectedJailbreakApp(null);
              }
            }
            setHoveringFile(null);
          } else {
            setHoveringFile(null);
          }
        }),
      )
      .then((stopListening) => {
        if (disposed) {
          stopListening();
        } else {
          unlisten = stopListening;
        }
      });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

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
          !isIosVersionBelow(selectedDevice.version, app.minVersion ?? "0.0"),
      ),
    );
  }, [selectedDevice, apps]);

  const [selectedApp, setSelectedApp] = useState<App | null>(null);
  const [selectedJailbreakApp, setSelectedJailbreakApp] = useState<
    [JailbreakApp, string] | null
  >(null);
  const [importedApp, setImportedApp] = useState<[string, string] | null>(null);

  const [showNonTrollstoreApps, setShowNonTrollstoreApps] = useState(true);
  const [trollstoreSelected, setTrollstoreSelected] = useState(true);

  const install = useCallback(
    (e: React.MouseEvent<HTMLButtonElement>) => {
      if (
        !selectedApp &&
        !importedApp &&
        !selectedJailbreakApp &&
        !trollstoreSelected
      ) {
        toast.error("No app selected");
        return;
      }
      if (!selectedDevice) {
        toast.error("No device selected");
        return;
      }
      if (!loggedInAs) {
        toast.error("Not logged in");
        return;
      }

      if (trollstoreSelected && trollstoreMatch) {
        if (!trollstoreMatch.rule.url) {
          toast.error("iloader cannot install TrollStore on this device");
        }
        startOperation(
          e.shiftKey && e.ctrlKey
            ? exportOperation
            : sideloadNoPairingOperation,
          trollstoreMatch.entry.name,
          trollstoreMatch.rule.url,
          false,
        );
        return;
      }
      if (selectedApp) {
        const variantName =
          variantOverrides[selectedApp.name] || selectedApp.variants[0].name;
        const variant = selectedApp.variants.find(
          (v) => v.name === variantName,
        );
        if (!variant) {
          toast.error(
            `Variant ${variantName} not found for app ${selectedApp.name}`,
          );
          return;
        }
        startOperation(
          e.shiftKey && e.ctrlKey
            ? exportOperation
            : selectedApp.placePairing
              ? sideloadWithPairingOperation
              : sideloadNoPairingOperation,
          selectedApp.name,
          variant.downloadUrl ?? variant.altSourceUrl,
          variant.altSourceUrl !== undefined,
          selectedApp.successMessageKey,
        );
        return;
      }

      if (selectedJailbreakApp) {
        startOperation(
          e.shiftKey && e.ctrlKey
            ? exportOperation
            : sideloadNoPairingOperation,
          selectedJailbreakApp[0].name,
          selectedJailbreakApp[1],
          false,
        );
        return;
      }
      if (importedApp) {
        startOperation(importOperation, importedApp[0], importedApp[1]);
        return;
      }
    },
    [
      selectedApp,
      variantOverrides,
      selectedDevice,
      loggedInAs,
      importedApp,
      selectedJailbreakApp,
      trollstoreSelected,
      trollstoreMatch,
      startOperation,
    ],
  );

  const [targetGuide, setTargetGuide] = useState<string | null>(null);

  useEffect(() => {
    if (jailbreakApp) {
      if (trollstoreMatch) {
        setTargetGuide(
          jailbreakApp[0].guides.trollstore ??
            jailbreakApp[0].guides.sideload ??
            null,
        );
      } else {
        setTargetGuide(jailbreakApp[0].guides.sideload ?? null);
      }
    } else {
      setTargetGuide(null);
    }
  }, [trollstoreMatch, jailbreakApp]);

  useEffect(() => {
    if (trollstoreMatch) {
      setShowNonTrollstoreApps(false);
      setTrollstoreSelected(true);
    } else {
      setShowNonTrollstoreApps(true);
      setTrollstoreSelected(false);
    }
  }, [trollstoreMatch]);

  useEffect(() => {
    onInstallHandlerChange?.(install);
    return () => onInstallHandlerChange?.(null);
  }, [install, onInstallHandlerChange]);

  useEffect(() => {
    if (
      selectedApp ||
      selectedJailbreakApp ||
      importedApp ||
      trollstoreSelected
    ) {
      setDisabled?.(false);
    } else {
      setDisabled?.(true);
    }
  }, [
    selectedApp,
    selectedJailbreakApp,
    importedApp,
    setDisabled,
    trollstoreSelected,
  ]);

  // This is a lot of gross ui stuff (i hate frontend dev) to try to get the layout to look good on as many edge cases as possible.
  // I most definitely missed something and there is most definitely a better way to do this
  const hasTrollstore = Boolean(trollstoreMatch);
  const hasJailbreak = Boolean(showNonTrollstoreApps && jailbreakInfo);
  const hasApps = showNonTrollstoreApps && appsToShow.length > 0;
  const sectionCount =
    Number(hasTrollstore) + Number(hasJailbreak) + Number(hasApps);
  const isSingleSection = sectionCount === 1;
  const useThreeColumnLayout = sectionCount === 3;

  const sectionLayoutClass = cn(
    "p-6 min-w-0",
    useThreeColumnLayout ? "@min-[900px]:flex-1" : "@min-[720px]:flex-1",
    isSingleSection
      ? "flex flex-col justify-center items-center text-center"
      : "flex flex-col justify-start items-start text-left",
  );

  const content = (
    <div className="@container flex flex-col min-h-full flex-1 grow w-full">
      <div
        className={cn(
          "flex flex-col",
          sectionCount > 0 && "border-b divide-y divide-border",
          useThreeColumnLayout
            ? "@min-[900px]:flex-row @min-[900px]:divide-y-0 @min-[900px]:divide-x"
            : "@min-[720px]:flex-row @min-[720px]:divide-y-0 @min-[720px]:divide-x",
        )}
      >
        {hasTrollstore && trollstoreMatch && (
          <section className={cn(sectionLayoutClass, "pb-10 relative")}>
            <h2
              className={cn(
                "font-bold mb-2",
                isSingleSection ? "text-3xl" : "text-2xl",
              )}
            >
              {t("next.install.trollstore.title")}
            </h2>
            <p className="mb-2">
              {trollstoreMatch?.rule.url
                ? t("next.install.trollstore.sideloadable")
                : t("next.install.trollstore.not_sideloadable")}{" "}
              <Trans
                i18nKey="next.install.visit_cfw_guide"
                components={{ guide: <CfwGuideButton /> }}
              />
            </p>
            <div
              className={cn(
                "flex flex-wrap gap-2 items-center w-full",
                isSingleSection ? "justify-center" : "justify-start",
              )}
            >
              {trollstoreMatch?.rule.url && (
                <Button
                  variant={"outline"}
                  onClick={() => {
                    if (trollstoreSelected) {
                      setTrollstoreSelected(false);
                    } else {
                      setTrollstoreSelected(true);
                      setSelectedApp(null);
                      setImportedApp(null);
                      setSelectedJailbreakApp(null);
                    }
                  }}
                  className={cn(
                    "h-auto flex flex-wrap gap-2 max-w-full",
                    isSingleSection ? "p-3" : "p-2",
                    trollstoreSelected && selectedCardStyling,
                  )}
                >
                  <img
                    src={
                      "https://theapplewiki.com/images/applewiki/b/b9/TrollStore.png"
                    }
                    className="w-10 h-10 rounded-[22.37%] [corner-shape:squircle]"
                  />
                  <p
                    className={cn(
                      "truncate",
                      isSingleSection ? "text-lg" : "text-base",
                    )}
                  >
                    {trollstoreMatch?.entry.name || "TrollStore"}
                  </p>
                </Button>
              )}
              <Button
                variant="secondary"
                className={cn(
                  "h-auto flex flex-wrap gap-2 max-w-full",
                  isSingleSection ? "p-3" : "p-2",
                )}
                onClick={() => {
                  client.openUrl(
                    "https://ios.cfw.guide" + trollstoreMatch.entry.guide,
                  );
                }}
              >
                <div className="flex flex-col items-start gap-1 max-w-[calc(100%-1rem)]">
                  <p className={cn("truncate", isSingleSection && "text-base")}>
                    {t("next.install.installation_guide")}
                  </p>
                </div>
                <ExternalLinkIcon className="size-5" />
              </Button>
            </div>
            <Button
              variant="ghost"
              className="underline absolute bottom-0 left-0"
              onClick={() => {
                setShowNonTrollstoreApps((old) => !old);
              }}
            >
              {t(
                "next.install.trollstore." +
                  (showNonTrollstoreApps ? "hide_others" : "show_others"),
              )}
            </Button>
          </section>
        )}
        {showNonTrollstoreApps && (
          <>
            {hasJailbreak && jailbreakInfo && (
              <section className={sectionLayoutClass}>
                {jailbreakApp && (
                  <>
                    <h2
                      className={cn(
                        "font-bold mb-2",
                        isSingleSection ? "text-3xl" : "text-2xl",
                      )}
                    >
                      {t("next.install.jailbreak.title")}
                    </h2>
                    <p className="mb-2">
                      {t("next.install.jailbreak.sideloadable")}{" "}
                      <Trans
                        i18nKey="next.install.visit_cfw_guide"
                        components={{
                          guide: <CfwGuideButton />,
                        }}
                      />
                    </p>
                    <div
                      className={cn(
                        "flex flex-wrap gap-2 w-full",
                        isSingleSection && "justify-center",
                      )}
                    >
                      <div>
                        <h3 className="font-bold text-md">
                          {t("next.install.jailbreak.recommended")}
                        </h3>
                        <div
                          className={cn(
                            "my-2 flex flex-wrap gap-2",
                            isSingleSection
                              ? "items-center justify-center"
                              : "items-start",
                          )}
                        >
                          <Button
                            variant={"outline"}
                            onClick={() => {
                              if (selectedJailbreakApp === jailbreakApp) {
                                setSelectedJailbreakApp(null);
                              } else {
                                setSelectedJailbreakApp(jailbreakApp);
                              }
                              setTrollstoreSelected(false);
                              setSelectedApp(null);
                              setImportedApp(null);
                            }}
                            className={cn(
                              "h-auto flex flex-wrap gap-2 max-w-full",
                              isSingleSection ? "p-3" : "p-2",
                              selectedJailbreakApp === jailbreakApp &&
                                selectedCardStyling,
                            )}
                          >
                            {(jailbreakInfo.info.icon ||
                              jailbreakApp[0].iconOverride) && (
                              <img
                                src={
                                  jailbreakInfo.info.icon
                                    ? "https://ios.cfw.guide/" +
                                      jailbreakInfo.info.icon
                                    : jailbreakApp[0].iconOverride
                                }
                                className="w-10 h-10 rounded-[22.37%] [corner-shape:squircle]"
                              />
                            )}
                            <p
                              className={cn(
                                "truncate",
                                isSingleSection ? "text-lg" : "text-base",
                              )}
                            >
                              {jailbreakInfo.name}
                            </p>
                          </Button>
                          {targetGuide && (
                            <div
                              className={cn(
                                "flex gap-2 items-start flex-wrap",
                                !isSingleSection && "mt-2",
                              )}
                            >
                              <Button
                                variant="link"
                                className={cn(
                                  "h-auto flex flex-wrap gap-2 max-w-full",
                                  isSingleSection ? "p-3" : "p-2",
                                )}
                                onClick={() => {
                                  client.openUrl(
                                    "https://ios.cfw.guide" + targetGuide,
                                  );
                                }}
                              >
                                <div className="flex flex-col items-start gap-1 max-w-[calc(100%-1rem)]">
                                  <p
                                    className={cn(
                                      "truncate",
                                      isSingleSection && "text-base",
                                    )}
                                  >
                                    {t(
                                      "next.install.jailbreak.installation_guide",
                                    )}
                                  </p>
                                </div>
                                <ExternalLinkIcon className="size-5" />
                              </Button>
                            </div>
                          )}
                        </div>
                      </div>
                    </div>
                  </>
                )}
                {!jailbreakApp && (
                  <>
                    <h2
                      className={cn(
                        "font-bold mb-2",
                        isSingleSection ? "text-3xl" : "text-2xl",
                      )}
                    >
                      {t("next.install.jailbreak.title")}
                    </h2>
                    <p className="mb-2">
                      {t("next.install.jailbreak.not_sideloadable")}{" "}
                      <Trans
                        i18nKey="next.install.visit_cfw_guide"
                        components={{ guide: <CfwGuideButton /> }}
                      />
                    </p>
                  </>
                )}
              </section>
            )}
            {hasApps && (
              <section className={sectionLayoutClass}>
                <h3
                  className={cn(
                    "font-bold mb-2",
                    isSingleSection ? "text-3xl" : "text-2xl",
                  )}
                >
                  {t("next.install.available_apps")}
                </h3>
                <div
                  className={cn(
                    "mt-2 flex flex-wrap gap-2 w-full",
                    isSingleSection && "justify-center",
                  )}
                >
                  {appsToShow.map((app) => (
                    <div
                      key={app.name}
                      className={cn(
                        "inline-flex shrink-0 items-center justify-center rounded-lg border border-border bg-background text-sm font-medium whitespace-nowrap transition-colors hover:bg-muted hover:text-foreground dark:border-input dark:bg-input/30 dark:hover:bg-input/50 h-auto flex-wrap gap-2 max-w-full",
                        isSingleSection ? "p-3" : "p-2",
                        selectedApp === app && selectedCardStyling,
                      )}
                    >
                      <Button
                        variant="ghost"
                        className="h-auto min-w-0 flex-1 justify-start gap-2 p-0 hover:bg-transparent active:bg-transparent dark:hover:bg-transparent dark:active:bg-transparent"
                        onClick={() => {
                          if (selectedApp === app) {
                            setSelectedApp(null);
                          } else {
                            setSelectedApp(app);
                          }
                          setTrollstoreSelected(false);
                          setImportedApp(null);
                          setSelectedJailbreakApp(null);
                        }}
                      >
                        {app.iconUrl && (
                          <img
                            src={app.iconUrl}
                            className="w-10 h-10 rounded-[22.37%] [corner-shape:squircle]"
                          />
                        )}
                        <p
                          className={cn(
                            "truncate",
                            isSingleSection ? "text-lg" : "text-base",
                          )}
                        >
                          {app.name}
                        </p>
                      </Button>
                      {app.variants.length > 1 && (
                        <Select
                          value={
                            variantOverrides[app.name] || app.variants[0].name
                          }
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
                              <SelectItem
                                key={variant.name}
                                value={variant.name}
                              >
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
          </>
        )}
      </div>
      <section className="pt-4 flex-1 flex flex-col">
        <Button
          className={
            "w-full  flex-1 flex justify-center align-center flex-col p-3" +
            (importedApp ? selectedStyling : "")
          }
          variant="ghost"
          onClick={() => {
            client.selectIpa().then((result) => {
              if (result) {
                setImportedApp(result);
                setTrollstoreSelected(false);
                setSelectedApp(null);
                setSelectedJailbreakApp(null);
              }
            });
          }}
        >
          <SquareArrowDownEnter className="size-6 lg:size-10" />
          <p className="text-base lg:text-lg">
            {importedApp
              ? t("next.install.import.imported", { name: importedApp[0] })
              : sectionCount === 0
                ? t("next.install.import.import")
                : t("next.install.import.or")}
          </p>
        </Button>
      </section>
    </div>
  );

  const hoveringComponent = hoveringFile ? (
    <div
      ref={installArea}
      className="absolute top-0 left-0 w-full h-full bg-black/60 z-10 flex items-center justify-center p-3 rounded-lg"
    >
      <div className="rounded-lg border-dashed border-4 border-white/70 w-full h-full flex items-center justify-center">
        <p className="text-white text-lg">{t("next.install.drag_drop_hint")}</p>
      </div>
    </div>
  ) : null;

  if (wizardMode) {
    return (
      <div className="flex flex-col items-center h-full min-h-0 w-full overflow-y-auto relative">
        {hoveringComponent}
        <div className="min-w-[min(100%,max(400px,35%))] flex flex-col gap-3 min-h-full w-full">
          {content}
        </div>
      </div>
    );
  }

  return (
    <Card className="grow flex flex-col min-w-[min(100%,max(400px,35%))] relative">
      {hoveringComponent}
      <CardHeader>
        <CardTitle className="text-xl">{t("next.install.title")}</CardTitle>
        <CardDescription>{t("next.install.description")}</CardDescription>
      </CardHeader>
      <CardContent className="h-full">{content}</CardContent>
      <CardFooter className="flex flex-2 flex-wrap">
        <Button
          disabled={
            !(selectedApp || selectedJailbreakApp || importedApp) ||
            !selectedDevice ||
            !loggedInAs
          }
          onClick={install}
        >
          {t("next.install.title")}
        </Button>
      </CardFooter>
    </Card>
  );
}
export default Install;
