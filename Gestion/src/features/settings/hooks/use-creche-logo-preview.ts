import { useCallback, useEffect, useRef, useState } from "react";

import { getCrecheLogoPreview } from "../api/creche-settings-api";

interface UseCrecheLogoPreviewResult {
  logoUrl: string | null;
  logoLoading: boolean;
  reload: () => void;
}

/**
 * Loads the already-saved logo (or `null` if none has been uploaded, or
 * no settings row exists yet) — mirrors `useEmployeePhotoPreview`
 * exactly, minus the id parameter (this is a singleton, there is
 * nothing to look up by id). A failure here falls back to `null`
 * rather than surfacing an error — a missing logo preview must never
 * block the rest of the Settings page from rendering.
 */
export function useCrecheLogoPreview(): UseCrecheLogoPreviewResult {
  const [logoUrl, setLogoUrl] = useState<string | null>(null);
  const [logoLoading, setLogoLoading] = useState(true);
  const latestRequestId = useRef(0);
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setLogoLoading(true);

    getCrecheLogoPreview()
      .then((url) => {
        if (requestId !== latestRequestId.current) return;
        setLogoUrl(url);
        setLogoLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[settings] get_creche_logo_preview_command failed:", err);
        setLogoUrl(null);
        setLogoLoading(false);
      });
  }, [reloadToken]);

  const reload = useCallback(() => setReloadToken((token) => token + 1), []);

  return { logoUrl, logoLoading, reload };
}
