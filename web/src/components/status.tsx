import type { ReactNode } from "react";

import { STATUS_NAMES } from "@/lib/format";
import { useI18n } from "@/lib/i18n";
import type { InstanceStatus } from "@/lib/types";
import { cn } from "@/lib/utils";

const TONE: Record<InstanceStatus, string> = {
  running: "text-ok",
  starting: "text-warn",
  installing: "text-warn",
  stopping: "text-warn",
  crashed: "text-destructive",
  stopped: "text-muted-foreground",
};

/** A small dark plate for a few words on a picture, in either theme. */
export const ON_PICTURE =
  "dark inline-flex h-8 w-fit items-center rounded-full bg-black/50 px-3 text-xs font-medium text-white backdrop-blur-md";

export function StatusDot({ status, className }: { status: InstanceStatus; className?: string }) {
  return (
    <span
      aria-hidden
      className={cn(
        "inline-block size-2 shrink-0 rounded-full bg-current",
        TONE[status],
        status === "running" && "status-live",
        className,
      )}
    />
  );
}

export function StatusLabel({ status, className }: { status: InstanceStatus; className?: string }) {
  const { t } = useI18n();
  return (
    <span className={cn("inline-flex items-center gap-2 text-sm font-medium", className)}>
      <StatusDot status={status} />
      <span className={TONE[status]}>{t(STATUS_NAMES[status])}</span>
    </span>
  );
}

/** The same on a dark plate, to stand on a picture. */
export function StatusChip({ status, children }: { status: InstanceStatus; children?: ReactNode }) {
  const { t } = useI18n();
  return (
    <span className={cn(ON_PICTURE, "gap-2")}>
      <StatusDot status={status} />
      {children || t(STATUS_NAMES[status])}
    </span>
  );
}
