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
import { Field, FieldLabel } from "@/components/ui/field";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useStore } from "@/lib/StoreContext";

// TODO: Fetch anisette list from server
// Old android servers
// let anisetteServers = [
//   ["ani.sidestore.io", "SideStore (.io)"],
//   ["ani.stikstore.app", "StikStore"],
//   ["ani.sidestore.app", "SideStore (.app)"],
//   ["ani.sidestore.zip", "SideStore (.zip)"],
//   ["ani.846969.xyz", "SideStore (.xyz)"],
//   ["ani.neoarz.xyz", "neoarz"],
//   ["ani.xu30.top", "SteX"],
//   ["anisette.wedotstud.io", "WE. Studio"],
// ];
// new windows servers
let anisetteServers = [
  ["mac-ani.jkcoxson.com", "Jkcoxson (Mac)"],
  ["new.ani.sidestore.io", "SideStore (Mac, .io)"],
  ["ani3.stikstore.app", "StikStore (Mac)"],
  // works ~50% of the time, and doesn't work with SMS 2FA
  ["ani.jkcoxson.com", "Jkcoxson (Windows)"],
  ["ani2.stikstore.app", "StikStore (Windows)"],
];

function Settings() {
  const { t } = useTranslation();

  return (
    <Card className="grow flex flex-col min-w-[min(100%,max(400px,35%))]">
      <CardHeader>
        <CardTitle className="text-xl">{t("next.settings.title")}</CardTitle>
        <CardDescription>{t("next.settings.description")}</CardDescription>
      </CardHeader>
      <CardContent className="h-full flex flex-col gap-3">
        <SettingsFields />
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

export function SettingsFields() {
  const [anisetteServer, setAnisetteServer] = useStore<string>(
    "newAnisetteServer",
    "mac-ani.jkcoxson.com",
  );
  const { t } = useTranslation();

  return (
    <>
      <LangSelect />
      <Field className="w-full">
        <FieldLabel>{t("settings.anisette_server")}</FieldLabel>
        <Select
          value={anisetteServer}
          onValueChange={(value) => setAnisetteServer(value)}
        >
          <SelectTrigger>
            <SelectValue placeholder="Anisette Server" />
          </SelectTrigger>
          <SelectContent>
            <SelectGroup>
              {anisetteServers.map(([value, label]) => (
                <SelectItem key={value} value={value}>
                  {label}
                </SelectItem>
              ))}
            </SelectGroup>
          </SelectContent>
        </Select>
      </Field>
    </>
  );
}
