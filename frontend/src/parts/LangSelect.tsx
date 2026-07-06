import { client } from "@/App";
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
import { useEffect } from "react";
import { Trans, useTranslation } from "react-i18next";

function LangSelect() {
  const [lang, setLang] = useStore<string>("lang", "en");

  useEffect(() => {
    i18n.changeLanguage(lang);
  }, [lang]);

  const { t } = useTranslation();

  return (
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
  );
}

export default LangSelect;
