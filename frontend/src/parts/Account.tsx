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
import type {
  TwoFactorCallbackParams,
  TwoFactorCallbackResponse,
} from "@/lib/client";
import { useStore } from "@/lib/StoreContext";
import { useMaxCerts } from "./MaxCertificates";
import type { Store } from "@tauri-apps/plugin-store";
import { Checkbox } from "@/components/ui/checkbox";

let loadAccountsPromise: Promise<Store> | undefined;
if ("__TAURI_INTERNALS__" in window) {
  loadAccountsPromise = import("@tauri-apps/plugin-store").then(({ load }) =>
    load("data.json"),
  );
}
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
  const [twoFactorParams, setTwoFactorParams] =
    useState<null | TwoFactorCallbackParams>(null);
  const resolve2FARef = useRef<
    ((response: TwoFactorCallbackResponse) => void) | null
  >(null);
  const { loggedInAs, setLoggedInAs } = useSideloader();
  const [storedIds, setStoredIds] = useState<string[]>([]);
  const [addAccountOpen, setAddAccountOpen] = useState<boolean>(false);
  const [storeCredentials, setStoreCredentials] = useState<boolean>(false);
  const [forceUpdateIds, setForceUpdateIds] = useState<number>(0);
  const { trigger } = useMaxCerts();

  const [anisetteServer] = useStore<string>(
    "newAnisetteServer",
    "mac-ani.jkcoxson.com",
  );

  const checkLoggedInStatus = async () => {
    try {
      const username = await client.logged_in_as();
      setLoggedInAs(username);
    } catch (e) {
      toast.error("Failed to check login status: " + e);
    }
  };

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

  useEffect(() => {
    let getStoredIds = async () => {
      if (!("__TAURI_INTERNALS__" in window)) return;
      let store = (await loadAccountsPromise) as Store;
      let ids = (await store.get<string[]>("ids")) ?? [];
      setStoredIds(ids);
    };
    getStoredIds();
    checkLoggedInStatus();
  }, [forceUpdateIds]);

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
      <Dialog open={twoFactorParams !== null}>
        <DialogContent showCloseButton={false}>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              if (resolve2FARef.current) {
                resolve2FARef.current({ SubmitCode: twoFactorCode.trim() });
                resolve2FARef.current = null;
              } else {
                toast.error("2FA callback not found");
              }
              setTwoFactorParams(null);
              setTwoFactorCode("");
            }}
          >
            <DialogHeader>
              <DialogTitle>{t("apple_id.two_factor_title")}</DialogTitle>
              <DialogDescription>
                {twoFactorParams?.unknown
                  ? t("next.apple_id.unknown_two_factor")
                  : twoFactorParams?.sms
                    ? t("next.apple_id.two_factor_prompt_sms", {
                        number: twoFactorParams?.numbers?.find(
                          (n) => n.id === twoFactorParams?.selectedNumberId,
                        )?.numberWithDialCode,
                      })
                    : t("apple_id.two_factor_prompt")}
              </DialogDescription>
            </DialogHeader>
            <FieldSet className="mb-4 mt-3 gap-2">
              {!twoFactorParams?.unknown && (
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
              )}
              {(twoFactorParams?.sms || twoFactorParams?.unknown) && (
                <>
                  <p className="text-sm text-muted-foreground">
                    {twoFactorParams?.unknown
                      ? t("next.apple_id.send_devices_prompt_unknown")
                      : t("next.apple_id.send_devices_prompt")}
                  </p>
                  <FieldGroup className="flex flex-row flex-start items-start gap-4 flex-wrap">
                    <Field className="max-w-fit">
                      <Button
                        type="button"
                        variant="outline"
                        className="max-w-fit"
                        onClick={() => {
                          if (resolve2FARef.current) {
                            resolve2FARef.current("SendToDevices");
                            resolve2FARef.current = null;
                          } else {
                            toast.error("2FA callback not found");
                          }
                          setTwoFactorParams(null);
                          setTwoFactorCode("");
                        }}
                      >
                        {t("next.apple_id.send_to_devices")}
                      </Button>
                    </Field>
                  </FieldGroup>
                </>
              )}
              {(twoFactorParams?.numbers.filter(
                (n) => n.id !== twoFactorParams?.selectedNumberId,
              ).length ?? 0) > 0 && (
                <>
                  <p className="text-sm text-muted-foreground">
                    {t("next.apple_id.send_sms_prompt")}
                  </p>
                  <FieldGroup className="flex flex-row flex-start items-start gap-4 flex-wrap">
                    {twoFactorParams?.numbers
                      .filter((n) => n.id !== twoFactorParams?.selectedNumberId)
                      .map((number) => (
                        <Field className="max-w-fit" key={number.id}>
                          <Button
                            type="button"
                            variant="outline"
                            className="max-w-fit"
                            onClick={() => {
                              if (resolve2FARef.current) {
                                resolve2FARef.current({
                                  SendSms: number.id,
                                });
                                resolve2FARef.current = null;
                              } else {
                                toast.error("2FA callback not found");
                              }
                              setTwoFactorParams(null);
                              setTwoFactorCode("");
                            }}
                          >
                            {number.numberWithDialCode}
                          </Button>
                        </Field>
                      ))}
                  </FieldGroup>
                </>
              )}
            </FieldSet>
            <DialogFooter>
              <FieldGroup className="gap-2">
                {!twoFactorParams?.unknown && (
                  <>
                    <Field>
                      <Button type="submit">{t("apple_id.submit")}</Button>
                    </Field>
                    <Field>
                      <Button
                        type="button"
                        variant="secondary"
                        onClick={() => {
                          if (resolve2FARef.current) {
                            resolve2FARef.current("ResendCode");
                            resolve2FARef.current = null;
                          } else {
                            toast.error("2FA callback not found");
                          }
                          setTwoFactorParams(null);
                          setTwoFactorCode("");
                        }}
                      >
                        {t("next.apple_id.resend_code")}
                      </Button>
                    </Field>
                  </>
                )}
                <Field>
                  <Button
                    type="button"
                    variant="destructive"
                    onClick={() => {
                      if (resolve2FARef.current) {
                        resolve2FARef.current("Abort");
                        resolve2FARef.current = null;
                      } else {
                        toast.error("2FA callback not found");
                      }
                      setTwoFactorParams(null);
                      setTwoFactorCode("");
                    }}
                  >
                    {t("common.cancel")}
                  </Button>
                </Field>
              </FieldGroup>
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
        toast.promise(client.logout(), {
          loading: t("apple_id.signing_out"),
          success: t("apple_id.signed_out_success"),
          error: (e) => err(t("apple_id.sign_out_failed"), e),
        });
        setForceUpdateIds((i) => i + 1);
        checkLoggedInStatus();
      }}
    >
      <LogOut />
      {t("apple_id.sign_out")}
    </Button>
  );

  const savedAccounts = (
    <>
      {storedIds.length !== 0 && "__TAURI_INTERNALS__" in window && (
        <div className="mb-2">
          <h3 className="text-base mb-2 mt-0 pt-0">
            {t("apple_id.saved_logins")}
          </h3>
          <div className="flex gap-3 flex-wrap">
            {storedIds.map((id) => (
              <div
                key={id}
                className="flex border rounded-md bg-secondary p-3 gap-2 flex-col items-center"
              >
                <div className="font-bold">{id}</div>
                <div className="flex flex-wrap w-full justify-center gap-2">
                  <Button type="button" onClick={() => doLogin(id, null)}>
                    {t("apple_id.login")}
                  </Button>
                  <Button
                    type="button"
                    variant="destructive"
                    onClick={() => {
                      let promise = async () => {
                        await client.deleteAccount(id);
                        setForceUpdateIds((v) => v + 1);
                      };
                      toast.promise(promise, {
                        loading: t("apple_id.deleting"),
                        error: (e) => err(t("apple_id.deletion_failed"), e),
                        success: t("apple_id.deleted_success"),
                      });
                    }}
                  >
                    {t("common.delete")}
                  </Button>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </>
  );
  const logInForm = (
    <>
      {(storedIds.length === 0 ||
        addAccountOpen ||
        !("__TAURI_INTERNALS__" in window)) && (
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
            <Field>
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
            {"__TAURI_INTERNALS__" in window && (
              <Field orientation="horizontal" data-disabled>
                <Checkbox
                  id="store-crednetials"
                  name="store-credentials"
                  checked={storeCredentials}
                  onCheckedChange={(e) => {
                    setStoreCredentials(e as boolean);
                  }}
                />
                <FieldLabel htmlFor="toggle-checkbox">
                  {t("apple_id.save_credentials")}
                </FieldLabel>
              </Field>
            )}
          </FieldGroup>
        </FieldSet>
      )}
    </>
  );

  const doLogin = useCallback(
    (email: string, password: string | null) => {
      let promise = client.login(
        email,
        password,
        anisetteServer,
        storeCredentials,
        (params) => {
          setTwoFactorParams(params);
          if (params.lastError) {
            toast.warning(params.lastError);
          }
          return new Promise((resolve) => {
            resolve2FARef.current = resolve;
          });
        },
        (certs) => {
          return trigger(certs);
        },
      );
      toast.promise(promise, {
        loading: t("apple_id.logging_in"),
        success: t("apple_id.logged_in_success"),
        error: (e) => err(t("apple_id.login_failed"), e),
      });
      promise.then(() => {
        setForceUpdateIds((i) => i + 1);
        checkLoggedInStatus();
        if (progressWizardCallback) {
          progressWizardCallback();
        }
      });
    },
    [twoFactorCode, t, progressWizardCallback, storeCredentials],
  );

  const formSubmit = useCallback(
    (e: React.SubmitEvent<HTMLFormElement>) => {
      e.preventDefault();
      doLogin(email, password);
    },

    [email, password, doLogin],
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
                <div className="min-w-[min(100%,max(400px,35%))] ">
                  <div className="flex items-center justify-center text-center">
                    {savedAccounts}
                  </div>
                  {logInForm}
                </div>
                <div className="flex justify-center gap-2">
                  {(storedIds.length === 0 ||
                    addAccountOpen ||
                    !("__TAURI_INTERNALS__" in window)) && (
                    <Button type="submit" className="w-fit">
                      <LogIn />
                      {t("apple_id.login")}
                    </Button>
                  )}{" "}
                  {storedIds.length !== 0 &&
                    "__TAURI_INTERNALS__" in window && (
                      <Button
                        type="button"
                        variant="outline"
                        onClick={() => setAddAccountOpen((old) => !old)}
                      >
                        {addAccountOpen
                          ? t("common.cancel")
                          : t("apple_id.add_account")}
                      </Button>
                    )}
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
      {dialogs}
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
            <CardContent className="h-full">
              {savedAccounts}
              {logInForm}
            </CardContent>

            <CardFooter className="flex gap-2 flex-wrap">
              {(storedIds.length === 0 ||
                addAccountOpen ||
                !("__TAURI_INTERNALS__" in window)) && (
                <Button type="submit" className="w-fit">
                  <LogIn />
                  {t("apple_id.login")}
                </Button>
              )}{" "}
              {storedIds.length !== 0 && "__TAURI_INTERNALS__" in window && (
                <Button
                  type="button"
                  variant="outline"
                  onClick={() => setAddAccountOpen((old) => !old)}
                >
                  {addAccountOpen
                    ? t("common.cancel")
                    : t("apple_id.add_account")}
                </Button>
              )}
            </CardFooter>
          </form>
        )}
      </Card>
    </>
  );
}
export default Account;
