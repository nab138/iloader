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
import i18n, { sortedLanguages } from "@/i18next";
import { useStore } from "@/lib/StoreContext";
import { client } from "@/App";
import { useEffect } from "react";
import { Trans, useTranslation } from "react-i18next";
import { toast } from "sonner";
import { IdCard, MonitorSmartphone } from "lucide-react";
import Logs from "./settings/Logs";
import Certificates from "./settings/Certificates";

function Settings() {
  const [lang, setLang] = useStore<string>("lang", "en");

  useEffect(() => {
    i18n.changeLanguage(lang);
  }, [lang]);

  const { t } = useTranslation();

  return (
    <Card className="grow flex flex-col min-w-[min(100%,max(400px,35%))]">
      <CardHeader>
        <CardTitle className="text-xl">{t("next.settings.title")}</CardTitle>
        <CardDescription>{t("next.settings.description")}</CardDescription>
      </CardHeader>
      <CardContent className="h-full">
        <Field className="w-full">
          <FieldLabel>{t("app.language")}</FieldLabel>
          <Select value={lang} onValueChange={(value) => setLang(value)}>
            <SelectTrigger>
              <SelectValue placeholder="Language" />
            </SelectTrigger>
            <SelectContent>
              <SelectGroup>
                {sortedLanguages.map(([value, label]) => (
                  <SelectItem key={value} value={value}>
                    {label}
                  </SelectItem>
                ))}
              </SelectGroup>
            </SelectContent>
          </Select>
          <FieldDescription>
            <Trans
              i18nKey="settings.language_hint"
              components={{
                translation: (
                  <span
                    onClick={() =>
                      client.openUrl(
                        "https://github.com/nab138/iloader-next?tab=readme-ov-file#translating",
                      )
                    }
                    role="link"
                    className="underline cursor-pointer text-primary"
                  />
                ),
              }}
            />
          </FieldDescription>
        </Field>
      </CardContent>
      <CardFooter className="flex gap-2 flex-wrap">
        <Certificates />
        <Button variant="outline" onClick={() => toast("Not implemented yet")}>
          <IdCard />
          {t("app_ids.manage")}
        </Button>
        <Button variant="outline" onClick={() => toast("Not implemented yet")}>
          <MonitorSmartphone />
          {t("pairing.manage")}
        </Button>
        <Logs />
      </CardFooter>
    </Card>
  );
}
export default Settings;
