import type { TFunction } from "i18next";
import { toast } from "sonner";

export const errorSuggestionKeys = {
  underage: ["underage"],
  account_locked: ["account_locked"],
  developer: [],
  auth: ["auth"],
  download: ["download"],
  house_arrest: ["house_arrest", "trust", "device_coms", "web_usb"],
  remote_pairing: ["trust", "pairing"],
  lockdown_pairing: ["trust", "pairing"],
  canceled: [],
  operation_update: [],
  device_coms: ["device_coms", "web_usb", "trust"],
  device_coms_with_message: ["device_coms", "web_usb", "trust"],
  usbmuxd: ["usbmuxd", "device_coms", "web_usb", "trust"],
  not_logged_in: ["not_logged_in"],
  no_device_selected: ["no_device_selected"],
  anisette: ["anisette"],
  keyring: ["keyring", "admin"],
  keyring_with_message: ["keyring", "admin"],
  storage: ["keyring", "admin", "filesystem"],
  misc: ["misc"],
  filesystem: ["filesystem", "admin"],
  not_enough_app_ids: ["not_enough_app_ids"],
  max_apps: ["max_apps"],
  web_usb: ["web_usb", "trust"],
} as const;

export type ErrorVariant = keyof typeof errorSuggestionKeys;

export type AppError = {
  type: ErrorVariant;
  message: string;
};

export const isErrorVariant = (value: string): value is ErrorVariant => {
  return value in errorSuggestionKeys;
};

const normalizeAnisetteServer = (anisetteServer: string) => {
  return anisetteServer.startsWith("http://") ||
    anisetteServer.startsWith("https://")
    ? anisetteServer
    : `https://${anisetteServer}`;
};

const dedupeSuggestions = (suggestions: string[]) => {
  return [...new Set(suggestions)];
};

const getSuggestionBlock = (
  t: TFunction,
  key: string,
  platform: "mac" | "windows" | "linux" | "web",
  anisetteServer: string,
) => {
  const rawSuggestions = t("error.suggestions." + key, {
    returnObjects: true,
    defaultValue: [],
    anisetteServerUrl: normalizeAnisetteServer(anisetteServer),
  }) as unknown;

  if (!Array.isArray(rawSuggestions)) {
    return [];
  }

  return rawSuggestions
    .filter((suggestion): suggestion is string => {
      if (typeof suggestion !== "string") {
        return false;
      }
      if (suggestion.startsWith("[platform::")) {
        const platformEnd = suggestion.indexOf("]");
        if (platformEnd !== -1) {
          const suggestionPlatform = suggestion.substring(11, platformEnd);
          console.log(
            "suggestion platform:",
            suggestionPlatform,
            "current platform:",
            platform,
          );
          if (suggestionPlatform === platform) {
            return true;
          }
        }
        return false;
      }
      return true;
    })
    .map((s) =>
      s
        .replace(/^\[platform::.*?\]/, "")
        // TODO: actually check ios version
        .replace(/\[ios::.*?\]/g, "")
        .trim(),
    );
};

export const getErrorSuggestions = (
  t: TFunction,
  type: ErrorVariant,
  platform: "mac" | "windows" | "linux" | "web",
  anisetteServer: string,
): string[] => {
  return dedupeSuggestions(
    errorSuggestionKeys[type].flatMap((key) =>
      getSuggestionBlock(t, key, platform, anisetteServer),
    ),
  );
};

export const parseLinkToken = (
  token: string,
): { url: string; text: string } | null => {
  const doubleColonMatch = token.match(/^\(\(link::([^)]+)\)\)$/);
  if (doubleColonMatch) {
    const url = doubleColonMatch[1].trim();
    return url ? { url, text: url } : null;
  }

  const singleColonMatch = token.match(/^\(\(link:([^)]+)\)\)$/);
  if (!singleColonMatch) {
    return null;
  }

  const payload = singleColonMatch[1].trim();
  if (!payload) {
    return null;
  }

  const lastColon = payload.lastIndexOf(":");
  if (lastColon > 0) {
    const possibleUrl = payload.slice(0, lastColon).trim();
    const possibleText = payload.slice(lastColon + 1).trim();
    if (possibleText && /^[a-z][a-z0-9+.-]*:\/\//i.test(possibleUrl)) {
      return { url: possibleUrl, text: possibleText };
    }
  }

  return { url: payload, text: payload };
};

export const copyError = (
  error: AppError | null,
  platform: "mac" | "windows" | "linux" | "web",
  t: TFunction,
) => {
  navigator.clipboard.writeText(
    `iloader Error Report
Type: ${error?.type ?? "unknown"}
Version: ${__APP_VERSION__}
Platform: ${platform}
` +
      "```\n" +
      (error?.message.replace(/^\n+/, "") ?? "unknown error") +
      "\n```",
  );
  toast.success(t("common.copied_success"));
};
