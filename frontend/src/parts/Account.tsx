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
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Field, FieldGroup, FieldLabel, FieldSet } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { client } from "@/App";
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { LogIn, LogOut } from "lucide-react";
import { useSideloader } from "@/lib/SideloaderContext";
import { usePlatform } from "@/lib/PlatformContext";
import { useError } from "@/lib/ErrorContext";

function Account({
  wizardMode,
  progressWizardCallback,
}: {
  wizardMode?: boolean;
  progressWizardCallback?: () => void;
}) {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [twoFactorCode, setTwoFactorCode] = useState("");
  const [dialogOpen, setDialogOpen] = useState(false);
  const resolve2FARef = useRef<((code: string) => void) | null>(null);
  const { loggedInAs, setLoggedInAs } = useSideloader();

  const checkLoggedInStatus = async () => {
    try {
      const username = await client.logged_in_as();
      setLoggedInAs(username);
    } catch (e) {
      toast.error("Failed to check login status: " + e);
    }
  };

  useEffect(() => {
    checkLoggedInStatus();
  }, []);

  const { t } = useTranslation();
  const { platform } = usePlatform();
  const { err } = useError();

  const [warningOpen, setWarningOpen] = useState<boolean>(false);
  const [warningAcknowledged, setWarningAcknowledged] =
    useState<boolean>(false);

  useEffect(() => {
    const acknowledged = localStorage.getItem("login_warning_acknowledged");
    setWarningAcknowledged(acknowledged === "true");
  }, []);

  const getWarnings = () => {
    const rawWarnings = t("next.web_warnings.login.notices", {
      returnObjects: true,
    }) as unknown;

    if (!Array.isArray(rawWarnings)) {
      return [];
    }

    return rawWarnings as string[];
  };

  const dialogs = (
    <>
      <Dialog
        open={warningOpen}
        onOpenChange={(open) => {
          if (open) setWarningOpen(open);
        }}
      >
        <DialogContent
          showCloseButton={false}
          className="sm:max-w-lg"
          onOpenAutoFocus={(event) => event.preventDefault()}
        >
          <form
            onSubmit={(e) => {
              e.preventDefault();
              setWarningOpen(false);
              setWarningAcknowledged(true);
              localStorage.setItem("login_warning_acknowledged", "true");
            }}
          >
            <DialogHeader>
              <DialogTitle>{t("next.web_warnings.login.title")}</DialogTitle>
              <DialogDescription>
                {t("next.web_warnings.login.description")}
              </DialogDescription>
              <ul className="list-disc ml-6  text-left text-muted-foreground">
                {getWarnings().map((notice, index) => (
                  <li key={index}>{notice}</li>
                ))}
              </ul>
              <DialogDescription className="mb-3">
                {t("next.web_warnings.login.confirm_prompt")}
              </DialogDescription>
            </DialogHeader>
            <DialogFooter>
              <Field>
                <Button variant="destructive">Continue</Button>
              </Field>
              <Button
                onClick={() =>
                  client.openUrl(
                    "https://github.com/nab138/iloader-next/releases",
                  )
                }
              >
                Download Desktop App
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      <Dialog
        open={dialogOpen}
        onOpenChange={(open) => {
          if (open) setDialogOpen(open);
        }}
      >
        <DialogContent showCloseButton={false}>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              if (resolve2FARef.current) {
                resolve2FARef.current(twoFactorCode);
                resolve2FARef.current = null;
              } else {
                toast.error("2FA callback not found");
              }
              setDialogOpen(false);
            }}
          >
            <DialogHeader>
              <DialogTitle>{t("apple_id.two_factor_title")}</DialogTitle>
              <DialogDescription>
                {t("apple_id.two_factor_prompt")}
              </DialogDescription>
            </DialogHeader>
            <FieldSet className="mb-4 mt-3">
              <FieldGroup>
                <Field>
                  <Input
                    placeholder="123456"
                    type="number"
                    required
                    autoFocus
                    className="[appearance:textfield] [&::-webkit-outer-spin-button]:appearance-none [&::-webkit-inner-spin-button]:appearance-none"
                    value={twoFactorCode}
                    onChange={(e) => setTwoFactorCode(e.target.value)}
                  />
                </Field>
              </FieldGroup>
            </FieldSet>
            <DialogFooter>
              <Field>
                <Button type="submit">{t("apple_id.submit")}</Button>
              </Field>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
    </>
  );

  const loggedInAsComponent = (
    <div className="flex items-center gap-4 border rounded-md bg-secondary p-3">
      <div className="flex flex-col items-start">
        <div className="text-xs font-normal text-muted-foreground">
          {t("apple_id.logged_in_as")}
        </div>
        <div className="text-base">
          {loggedInAs?.first_name} {loggedInAs?.last_name}
        </div>
      </div>

      <div className="ml-auto flex flex-col items-end text-sm font-normal text-muted-foreground">
        <div>{loggedInAs?.email}</div>
      </div>
    </div>
  );

  const logOutButton = (
    <Button
      variant="destructive"
      onClick={async () => {
        alert("todo");
      }}
    >
      <LogOut />
      {t("apple_id.sign_out")}
    </Button>
  );

  const logInForm = (
    <FieldGroup>
      <FieldSet>
        <FieldGroup className="gap-4">
          <Field>
            <FieldLabel htmlFor="account-email">
              {t("next.apple_id.email_label")}
            </FieldLabel>
            <Input
              id="account-email"
              placeholder="example@icloud.com"
              type="email"
              required
              value={email}
              onChange={(e) => {
                if (!warningAcknowledged && platform === "web")
                  setWarningOpen(true);
                setEmail(e.target.value);
              }}
            />
          </Field>
          <Field className="mb-5">
            <FieldLabel htmlFor="account-password">
              {t("next.apple_id.password_label")}
            </FieldLabel>
            <Input
              id="account-password"
              placeholder="••••••••"
              type="password"
              required
              value={password}
              onChange={(e) => {
                if (!warningAcknowledged && platform === "web")
                  setWarningOpen(true);
                setPassword(e.target.value);
              }}
            />
          </Field>
        </FieldGroup>
      </FieldSet>
    </FieldGroup>
  );

  const formSubmit = useCallback(
    (e: React.SubmitEvent<HTMLFormElement>) => {
      e.preventDefault();
      let promise = client.login(email, password, () => {
        setDialogOpen(true);
        return new Promise((resolve) => {
          resolve2FARef.current = resolve;
        });
      });
      toast.promise(promise, {
        loading: t("apple_id.logging_in"),
        success: t("apple_id.logged_in_success"),
        error: (e) => err(t("apple_id.login_failed"), e),
      });
      promise.then(() => {
        checkLoggedInStatus();
        if (progressWizardCallback) {
          progressWizardCallback();
        }
      });
    },
    [email, password, twoFactorCode, t, progressWizardCallback],
  );
  if (wizardMode) {
    return (
      <>
        {dialogs}
        {loggedInAs ? (
          <div className="flex flex-col gap-2">
            <div className="flex flex-col gap-2 flex-1">
              <div>{loggedInAsComponent}</div>
              <div className="flex justify-center">{logOutButton}</div>
            </div>
          </div>
        ) : (
          <form className="contents" onSubmit={formSubmit}>
            <div className="flex flex-col gap-2">
              <div className="flex flex-col gap-2 flex-1 justify-center items-center ">
                <div className="min-w-[min(100%,max(400px,35%))]">
                  {logInForm}
                </div>
                <div className="flex justify-center">
                  <Button type="submit" className="w-fit">
                    <LogIn />
                    {t("apple_id.login")}
                  </Button>
                </div>
              </div>
            </div>
          </form>
        )}
      </>
    );
  }

  return (
    <>
      <Card className="min-w-[min(100%,max(400px,35%))] flex-1">
        <CardHeader>
          <CardTitle className="text-xl">{t("apple_id.title")}</CardTitle>

          <CardDescription>{t("next.apple_id.description")}</CardDescription>
        </CardHeader>
        {loggedInAs ? (
          <>
            <CardContent className="h-full">{loggedInAsComponent}</CardContent>
            <CardFooter>{logOutButton}</CardFooter>
          </>
        ) : (
          <form className="contents" onSubmit={formSubmit}>
            <CardContent className="h-full">{logInForm}</CardContent>
            <CardFooter>
              <Button type="submit" className="w-fit">
                <LogIn />
                {t("apple_id.login")}
              </Button>
            </CardFooter>
          </form>
        )}
      </Card>
    </>
  );
}
export default Account;
