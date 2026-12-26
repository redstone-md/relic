import { type Pictured, pictureOf } from "@/lib/scenes";
import { cn } from "@/lib/utils";

/** The landscape or banner of a server, filling its parent. Decorative. */
export function Picture({
  of,
  size,
  className,
}: {
  of: Pictured;
  size: "wide" | "card";
  className?: string;
}) {
  return (
    <img
      src={pictureOf(of, size)}
      alt=""
      referrerPolicy="no-referrer"
      draggable={false}
      className={cn("size-full object-cover", className)}
    />
  );
}
