import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Field, FieldLabel } from "@/components/ui/field";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { LogLevel, useLogs } from "@/lib/LogContext";
import { useStore } from "@/lib/StoreContext";
import { FileClock } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Virtuoso } from "react-virtuoso";

function Logs() {
  const [logLevel, setLogLevel] = useStore<string>(
    "logLevel",
    String(LogLevel.Info),
  );
  const [open, setOpen] = useState<boolean>(false);
  const { t } = useTranslation();

  const logLevelOptions = useMemo(
    () => [
      // { value: String(LogLevel.Trace), label: "Trace" },
      [String(LogLevel.Debug), t("settings.debug")],
      [String(LogLevel.Info), t("settings.info")],
      [String(LogLevel.Warn), t("settings.warn")],
      [String(LogLevel.Error), t("settings.error")],
    ],
    [t],
  );

  const logs = useLogs();

  const filteredLogs = useMemo(() => {
    return logs.filter((log) => {
      return log.level >= Number(logLevel);
    });
  }, [logs, logLevel]);

  useEffect(() => {
    // listen for ctrl + l to open logs
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key === "l") {
        e.preventDefault();
        setOpen(true);
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => {
      window.removeEventListener("keydown", handleKeyDown);
    };
  }, []);

  return (
    <>
      <Button variant="outline" onClick={() => setOpen(true)}>
        <FileClock />
        {t("settings.view_logs")}
      </Button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent className="min-w-[min(90vw,1600px)] h-[85vh] md:h-[70vh] flex flex-col">
          <DialogHeader>
            <DialogTitle>{t("settings.logs")}</DialogTitle>
            <DialogDescription>
              {t("next.settings.logs_description")}
            </DialogDescription>
          </DialogHeader>
          <div className="flex flex-col h-full grow">
            <Field className="w-full">
              <FieldLabel>{t("settings.log_level")}</FieldLabel>
              <Select
                value={logLevel}
                onValueChange={(value) => setLogLevel(value)}
              >
                <SelectTrigger>
                  <SelectValue placeholder={t("settings.log_level")} />
                </SelectTrigger>
                <SelectContent>
                  <SelectGroup>
                    {logLevelOptions.map(([value, label]) => (
                      <SelectItem key={value} value={value}>
                        {label}
                      </SelectItem>
                    ))}
                  </SelectGroup>
                </SelectContent>
              </Select>
            </Field>
            <div className="bg-black/80 font-mono rounded-sm border border-border mt-4 grow h-full p-1">
              {filteredLogs.length > 0 ? (
                <Virtuoso
                  className="select-text whitespace-nowrap"
                  data={filteredLogs}
                  followOutput="smooth"
                  initialTopMostItemIndex={filteredLogs.length - 1}
                  itemContent={(_index, log) => (
                    <div>
                      <span className="text-gray-600">[{log.timestamp}]</span>{" "}
                      {getHtmlForLevel(log.level)}{" "}
                      {log.target ? (
                        <span className="text-gray-400">{log.target}</span>
                      ) : (
                        ""
                      )}{" "}
                      {log.message}
                    </div>
                  )}
                />
              ) : (
                <pre className="select-text whitespace-nowrap">
                  <div>{t("settings.no_logs_yet")}</div>
                </pre>
              )}
            </div>
          </div>
        </DialogContent>
      </Dialog>
    </>
  );
}

export default Logs;

function getHtmlForLevel(level: LogLevel) {
  switch (level) {
    case LogLevel.Trace:
      return <span className="text-purple-500">[TRACE]</span>;
    case LogLevel.Debug:
      return <span className="text-blue-500">[DEBUG]</span>;
    case LogLevel.Info:
      return <span className="text-green-500">[INFO]</span>;
    case LogLevel.Warn:
      return <span className="text-orange-500">[WARN]</span>;
    case LogLevel.Error:
      return <span className="text-red-500">[ERROR]</span>;
    default:
      return <span className="text-gray-500">[UNKNOWN]</span>;
  }
}
