import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { IdCard } from "lucide-react";
import Logs from "./settings/Logs";
import Certificates from "./settings/Certificates";
import Pairing from "./settings/Pairing";
import LangSelect from "./LangSelect";

function Settings() {
  const { t } = useTranslation();

  return (
    <Card className="grow flex flex-col min-w-[min(100%,max(400px,35%))]">
      <CardHeader>
        <CardTitle className="text-xl">{t("next.settings.title")}</CardTitle>
        <CardDescription>{t("next.settings.description")}</CardDescription>
      </CardHeader>
      <CardContent className="h-full">
        <LangSelect />
      </CardContent>
      <CardFooter className="flex gap-2 flex-wrap">
        <Certificates />
        <Button variant="outline" onClick={() => toast("Not implemented yet")}>
          <IdCard />
          {t("app_ids.manage")}
        </Button>
        <Pairing />
        <Logs />
      </CardFooter>
    </Card>
  );
}
export default Settings;
