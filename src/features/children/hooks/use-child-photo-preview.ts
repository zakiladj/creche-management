import { useEffect, useRef, useState } from "react";

import { getChildPhotoPreview } from "../api/children-api";

interface UseChildPhotoPreviewResult {
  photoUrl: string | null;
  photoLoading: boolean;
}

/**
 * Loads the already-saved photo for a child (or `null` if it has none). A
 * failure here (e.g. a missing/corrupted file) falls back to `null` rather
 * than surfacing an error — a missing photo preview should never block the
 * rest of the Details/Edit page from rendering.
 */
export function useChildPhotoPreview(id: number): UseChildPhotoPreviewResult {
  const [photoUrl, setPhotoUrl] = useState<string | null>(null);
  const [photoLoading, setPhotoLoading] = useState(true);
  const latestRequestId = useRef(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setPhotoLoading(true);

    getChildPhotoPreview(id)
      .then((url) => {
        if (requestId !== latestRequestId.current) return;
        setPhotoUrl(url);
        setPhotoLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[children] get_child_photo_preview failed:", err);
        setPhotoUrl(null);
        setPhotoLoading(false);
      });
  }, [id]);

  return { photoUrl, photoLoading };
}
