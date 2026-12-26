import { useMutation } from "@tanstack/react-query";
import { toast } from "sonner";

import { message } from "@/lib/api";
import { patchProperties, readText, writeText } from "@/lib/fs";

export const PROPERTIES_FILE = "server.properties";

/** Writes changed settings into the file and leaves the rest of it alone. */
export function useSaveProperties(id: string, done: () => Promise<void>) {
  return useMutation({
    mutationFn: async (changes: Map<string, string>) => {
      // Read again: the server may have rewritten the file since the page loaded.
      const text = await readText(id, PROPERTIES_FILE);
      await writeText(id, PROPERTIES_FILE, patchProperties(text, changes));
    },
    onSuccess: done,
    onError: (error) => toast.error(message(error)),
  });
}
