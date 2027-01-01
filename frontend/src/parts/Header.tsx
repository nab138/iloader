import { Button } from "@/components/ui/button";
import logo from "../assets/iloader.svg";
import { client } from "@/App";
import { ExternalLinkIcon } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useStore } from "@/lib/StoreContext";
import { Badge } from "@/components/ui/badge";

const BETA = true;

function Header() {
  const { t } = useTranslation();
  const [advancedMode, setAdvancedMode] = useStore<boolean>("advanced", false);
  return (
    <header className="sticky top-0 z-50 p-4 bg-card border-b border-border flex items-center justify-center md:justify-between flex-wrap gap-3">
      <div className="flex items-center gap-4 flex-wrap justify-center">
        <img src={logo} alt="iloader" className="w-13" />
        <div>
          <h1 className="font-extrabold text-3xl">iloader™</h1>
          <span className="text-muted-foreground m-0">{t("subtitle")}</span>
        </div>
        <Badge
          variant={BETA ? undefined : "secondary"}
          className="bg-yellow-900 text-yellow-200"
        >
          {BETA ? "Beta " : ""}v{__APP_VERSION__}
        </Badge>
      </div>
      <div className="flex gap-4 flex-wrap justify-center items-center">
        <div className="flex flex-col items-center gap-1">
          <p className="text-sm font-mono">
            {advancedMode
              ? t("next.misc.advanced_mode")
              : t("next.misc.guided_mode")}
          </p>
          <Button
            variant="outline"
            size="sm"
            onClick={() => setAdvancedMode(!advancedMode)}
          >
            {advancedMode
              ? t("next.misc.advanced_mode_hint")
              : t("next.misc.guided_mode_hint")}
          </Button>
        </div>
        <div className="flex flex-col items-end center">
          <Button
            variant="ghost"
            onClick={() =>
              client.openUrl("https://github.com/nab138/iloader/tree/next")
            }
            className="pr-0 m-0 p-0"
          >
            {t("app.github")} <ExternalLinkIcon />
          </Button>
          <Button
            variant="ghost"
            onClick={() => client.openUrl("https://github.com/sponsors/nab138")}
            className="pr-0 m-0 p-0"
          >
            ❤️ {t("app.donate")} <ExternalLinkIcon />
          </Button>
        </div>
      </div>
    </header>
  );
}

export default Header;
