import React, {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import {
  type AppError,
  copyError,
  type ErrorVariant,
  getErrorSuggestions,
  isErrorVariant,
  parseLinkToken,
} from "@/lib/error";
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
import { useSupport } from "./SupportContext";

export const ErrorContext = createContext<{
  err: (msg: string, err: AppError) => string;
  getErrCallback: (msg: string, err: AppError) => [string, () => void];
}>({ err: () => "", getErrCallback: () => ["", () => {}] });

export const ErrorProvider: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => {
  const { t } = useTranslation();
  const [msg, setMsg] = useState<string | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [simpleError, setSimpleError] = useState<string | null>(null);
  const [moreDetailsOpen, setMoreDetailsOpen] = useState<boolean>(false);
  const [suggestions, setSuggestions] = useState<string[]>([]);
  const [anisetteServer] = useStore<string>(
    "newAnisetteServer",
    "mac-ani.jkcoxson.com",
  );
  const { platform } = usePlatform();
  const { showSupportDialog } = useSupport();

  const getSuggestions = useCallback(
    (type: ErrorVariant): string[] => {
      if (!isErrorVariant(type)) {
        type = "misc";
      }
      return getErrorSuggestions(t, type, platform, anisetteServer);
    },
    [anisetteServer, t, platform],
  );

  useEffect(() => {
    if (!error) {
      setSimpleError(null);
      setSuggestions([]);
      return;
    }
    setSuggestions(getSuggestions(error.type));
    // a little bit gross but it gets the job done.
    let lines =
      error?.message.split("\n").filter((line) => line.includes("●")) ?? [];
    if (lines.length > 0) {
      setSimpleError(lines[lines.length - 1].replace(/●\s*/, "").trim());
    }
  }, [error, getSuggestions]);

  return (
    <ErrorContext.Provider
      value={{
        err: (msg: string, err: AppError) => {
          if (typeof err === "string") {
            err = { type: "misc", message: err };
          }
          if (err.type === "canceled") {
            console.log(err.message + " canceled");
            return msg;
          }
          setMsg(msg);
          setError(err);
          setMoreDetailsOpen(false);
          return msg;
        },
        getErrCallback: (msg: string, err: AppError) => {
          if (typeof err === "string") {
            err = { type: "misc", message: err };
          }
          let simpleError = err.message;
          let lines =
            error?.message.split("\n").filter((line) => line.includes("●")) ??
            [];
          if (lines.length > 0) {
            simpleError = lines[lines.length - 1].replace(/●\s*/, "").trim();
          }
          return [
            `${msg}: ${simpleError}`,
            () => {
              setMsg(msg);
              setError(err);
              setMoreDetailsOpen(false);
            },
          ];
        },
      }}
    >
      <Dialog
        open={error !== null || msg !== null}
        onOpenChange={(open) => {
          if (!open) {
            setError(null);
            setMsg(null);
            setMoreDetailsOpen(false);
          }
        }}
      >
        <DialogContent className="flex w-fit max-w-[calc(100vw-2rem)] flex-col !w-fit !max-w-[calc(100vw-2rem)] sm:!max-w-[calc(100vw-2rem)]">
          <DialogHeader>
            <DialogTitle className="text-xl">
              {t("error.title", { msg: msg ?? t("error.unknown") })}
            </DialogTitle>
            <DialogDescription>{t("next.error_description")}</DialogDescription>
          </DialogHeader>
          <div className="flex w-max max-w-full flex-col">
            {simpleError && (
              <pre className="bg-black p-2 overflow-x-auto w-full rounded-sm border border-border select-text">
                {simpleError}
              </pre>
            )}
            {simpleError && (
              <Button
                variant="ghost"
                className="w-fit underline"
                onClick={() => setMoreDetailsOpen(!moreDetailsOpen)}
              >
                {t("common.more_details")} {moreDetailsOpen ? "▲" : "▼"}
              </Button>
            )}
            {/* this measure element is here to keep the dialog wide enough to display the full more details section so it doesn't akwardly expand when opened*/}
            {error && simpleError && !moreDetailsOpen && (
              <pre className="bg-black overflow-x-auto w-full rounded-sm border border-border select-text max-h-0 px-2 py-0 m-0 invisible overflow-hidden leading-[0]">
                {error.message.replace(/^\n+/, "")}
              </pre>
            )}
            {error && (moreDetailsOpen || !simpleError) && (
              <pre
                className={`bg-black p-2 overflow-x-auto w-full rounded-sm border border-border select-text mb-2`}
              >
                {error.message.replace(/^\n+/, "")}
              </pre>
            )}
            <div className="mb-2">
              {suggestions.length > 0 && (
                <>
                  <h3 className="text-base font-bold">
                    {t("next.error.suggestions_heading")}
                  </h3>
                  {error?.type != "misc" && (
                    <h4 className="text-sm text-muted-foreground mb-1">
                      {t("next.error.suggestions_subheading")}
                    </h4>
                  )}
                </>
              )}
              {suggestions.length > 0 && (
                <ul className="list-disc pl-5 space-y-1">
                  {suggestions.map((s) => (
                    <li key={s}>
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
                                className="underline cursor-pointer"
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
            </div>
            <p className="text-sm text-muted-foreground mb-3">
              {t("next.error.support_message")}
            </p>

            <DialogFooter>
              <Button
                variant={"outline"}
                className="w-fit"
                onClick={() => copyError(error, platform, anisetteServer, t)}
              >
                {t("common.copy_to_clipboard")}
              </Button>
              <Button
                variant={"outline"}
                onClick={() => {
                  showSupportDialog(error ?? { type: "misc", message: "" });
                }}
              >
                {t("next.error.get_support")}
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
          </div>
        </DialogContent>
      </Dialog>
      {children}
    </ErrorContext.Provider>
  );
};

export const useError = () => {
  return useContext(ErrorContext);
};
