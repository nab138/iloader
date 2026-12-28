import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function isIosVersionBelow(version: string, target: string): boolean {
  const [major, minor] = version.split(".").map(Number);
  const [target_major, target_minor] = target.split(".").map(Number);
  return (
    major < target_major || (major === target_major && minor < target_minor)
  );
}

export function isIosVersionAtMost(version: string, target: string): boolean {
  const [major, minor] = version.split(".").map(Number);
  const [target_major, target_minor] = target.split(".").map(Number);
  return (
    major < target_major || (major === target_major && minor <= target_minor)
  );
}

export function isIosVersionAtLeast(version: string, target: string): boolean {
  const [major, minor] = version.split(".").map(Number);
  const [target_major, target_minor] = target.split(".").map(Number);
  return (
    major > target_major || (major === target_major && minor >= target_minor)
  );
}
