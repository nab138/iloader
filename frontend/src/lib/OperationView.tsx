import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useOperations } from "./OperationContext";
import {
  Circle,
  CircleCheck,
  CircleMinus,
  CircleX,
  LoaderCircle,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  copyError,
  getErrorSuggestions,
  parseLinkToken,
  type ErrorVariant,
} from "./error";
import { usePlatform } from "./PlatformContext";
import { useStore } from "./StoreContext";
import { client } from "../App";
import { Progress } from "@/components/ui/progress";
import { useSupport } from "./SupportContext";

function OperationView() {
  const { t } = useTranslation();
  const { state, clearOperation } = useOperations();
  const [moreDetailsOpen, setMoreDetailsOpen] = useState(false);
  const [anisetteServer] = useStore<string>(
    "newAnisetteServer",
    "mac-ani.jkcoxson.com",
  );
  const { platform } = usePlatform();
  const [suggestions, setSuggestions] = useState<string[]>([]);
  const [specialErrorType, setSpecialErrorType] = useState<
    "underage" | "max_apps" | "max_app_ids" | null
  >(null);

  const getSuggestions = useCallback(
    (type: ErrorVariant): string[] => {
      return getErrorSuggestions(t, type, platform, anisetteServer);
    },
    [anisetteServer, t, platform],
  );
  const { showSupportDialog } = useSupport();

  useEffect(() => {
    if (!state) return;
    if (state.failed.length > 0) {
      const suggestionSet = new Set<string>();
      for (let f of state.failed) {
        if (f.extra_details.type === "underage") {
          setSpecialErrorType("underage");
        } else if (f.extra_details.type === "max_apps") {
          setSpecialErrorType("max_apps");
        } else if (f.extra_details.type === "not_enough_app_ids") {
          setSpecialErrorType("max_app_ids");
        }
        for (const suggestion of getSuggestions(f.extra_details.type)) {
          suggestionSet.add(suggestion);
        }
      }
      setSuggestions([...suggestionSet]);
    }
  }, [state, getSuggestions]);

  if (!state) return null;
  const operation = state.current;
  const opFailed = state.failed.length > 0;
  const done =
    (opFailed &&
      state.started.length == state.completed.length + state.failed.length) ||
    state.completed.length == operation.steps.length;

  return (
    <Dialog
      open
      onOpenChange={(change) => {
        if (done && !change) clearOperation();
      }}
    >
      <DialogContent
        showCloseButton={opFailed || done}
        className="min-w-[min(50vw,800px)]"
      >
        <DialogHeader>
          <DialogTitle className="text-xl">
            {done && !opFailed && operation.successTitleKey
              ? t(operation.successTitleKey, { app: state.appName })
              : t(operation.titleKey, { app: state.appName })}
          </DialogTitle>
          <DialogDescription className="text-base">
            {done
              ? opFailed
                ? t("operation.failed")
                : t("operation.completed")
              : t("operation.please_wait")}
          </DialogDescription>
        </DialogHeader>
        <div className="flex flex-col gap-4 min-w-0">
          {operation.steps.map((step) => {
            let failed = state.failed.find((f) => f.step_id == step.id);
            let completed = state.completed.includes(step.id);
            let started = state.started.find((s) => s.step_id == step.id);
            let notStarted = !failed && !completed && !started;
            let progress = started?.progress ?? 0;

            // a little bit gross but it gets the job done.
            let lines =
              failed?.extra_details.message
                ?.split("\n")
                .filter((line) => line.includes("●")) ?? [];
            let errorShort =
              lines[lines.length - 1]?.replace(/●\s*/, "").trim() ?? "";

            return (
              <div
                key={step.id}
                className="flex flex-col gap-2 bg-muted p-2 rounded-lg border min-w-0"
              >
                <div className="flex items-center gap-2">
                  <div>
                    {failed && <CircleX className="text-destructive" />}
                    {!failed && completed && (
                      <CircleCheck className="text-green-700" />
                    )}
                    {!failed && !completed && started && (
                      <LoaderCircle className="animate-spin" />
                    )}
                    {notStarted && !opFailed && (
                      <Circle className="text-muted-foreground" />
                    )}
                    {notStarted && opFailed && (
                      <CircleMinus className="text-muted-foreground" />
                    )}
                  </div>
                  <div>{t(step.titleKey, { app: state.appName })}</div>
                </div>
                {started && !completed && !failed && !step.hideProgress && (
                  <Progress value={progress * 100} className="bg-card" />
                )}
                {failed && (
                  <div className="flex flex-col gap-2 w-full min-w-0">
                    <pre className="text-xs font-mono  whitespace-pre overflow-x-auto bg-background p-2 rounded-md border max-w-full">
                      {!errorShort
                        ? failed.extra_details.message?.replace(/^\n+/, "")
                        : errorShort}
                    </pre>
                    {errorShort !== "" &&
                      errorShort !== null &&
                      errorShort !== undefined && (
                        <div className="flex flex-col min-w-0">
                          <button
                            className="text-xs text-muted-foreground hover:text-foreground text-left w-full"
                            onClick={() => setMoreDetailsOpen((prev) => !prev)}
                          >
                            {t("common.more_details")}{" "}
                            {moreDetailsOpen ? "▲" : "▼"}
                          </button>
                          {moreDetailsOpen && (
                            <pre className="mt-2 text-xs font-mono text-muted-foreground whitespace-pre overflow-x-auto bg-background/50 p-2 rounded-md border max-w-full">
                              {failed.extra_details.message?.replace(
                                /^\n+/,
                                "",
                              )}
                            </pre>
                          )}
                        </div>
                      )}
                  </div>
                )}
              </div>
            );
          })}
        </div>
        {done && (
          <div className="flex gap-2 flex-col">
            {!opFailed && state.successMessageKey && (
              <p>{t(state.successMessageKey)}</p>
            )}
            {opFailed && (
              <div>
                {specialErrorType !== "max_app_ids" &&
                  suggestions.length > 0 && (
                    <>
                      <h3 className="text-base font-bold">
                        {t("next.error.suggestions_heading")}
                      </h3>
                      {state.failed[0]?.extra_details?.type != "misc" && (
                        <h4 className="text-sm text-muted-foreground mb-1">
                          {t("next.error.suggestions_subheading")}
                        </h4>
                      )}
                    </>
                  )}
                {suggestions.length > 0 && (
                  <ul>
                    {suggestions.map((s) => (
                      <li key={s} className="text-base ml-6 list-disc">
                        {s
                          .split(/(\(\(link:[^)]+\)\)|\(\(link:[^)]+\)\))/g)
                          .map((part, index) => {
                            const parsed = parseLinkToken(part);
                            if (parsed) {
                              const { url, text } = parsed;
                              return (
                                <span
                                  key={index}
                                  onClick={() => client.openUrl(url)}
                                  role="link"
                                  className="text-primary underline cursor-pointer"
                                >
                                  {text}
                                </span>
                              );
                            }
                            return <span key={index}>{part}</span>;
                          })}
                      </li>
                    ))}
                  </ul>
                )}
                {specialErrorType === null && (
                  <p className="text-sm text-muted-foreground mt-2">
                    {t("next.error.support_message")}
                  </p>
                )}
              </div>
            )}
          </div>
        )}
        {done && (
          <DialogFooter>
            {opFailed && (
              <>
                <Button
                  variant={"outline"}
                  className="w-fit"
                  onClick={() =>
                    copyError(
                      state.failed[0]?.extra_details,
                      platform,
                      anisetteServer,
                      t,
                    )
                  }
                >
                  {t("common.copy_to_clipboard")}
                </Button>
                {specialErrorType === null && (
                  <Button
                    variant={"outline"}
                    onClick={() => {
                      showSupportDialog(
                        state.failed[0]?.extra_details ?? {
                          type: "misc",
                          message: "",
                        },
                      );
                    }}
                  >
                    {t("next.error.get_support")}
                  </Button>
                )}
              </>
            )}
            <Button onClick={clearOperation}>{t("common.dismiss")}</Button>
          </DialogFooter>
        )}
      </DialogContent>
    </Dialog>
  );
}

export default OperationView;
