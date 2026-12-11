import { useEffect, useRef, useState } from "react";

import { getEmployeePhotoPreview } from "../api/employees-api";

interface UseEmployeePhotoPreviewResult {
  photoUrl: string | null;
  photoLoading: boolean;
}

/**
 * Loads the already-saved photo for an employee (or `null` if it has
 * none) — mirrors `useChildPhotoPreview` exactly. A failure here (e.g. a
 * missing/corrupted file) falls back to `null` rather than surfacing an
 * error — a missing photo preview should never block the rest of the
 * Detail/Edit page from rendering.
 */
export function useEmployeePhotoPreview(id: number): UseEmployeePhotoPreviewResult {
  const [photoUrl, setPhotoUrl] = useState<string | null>(null);
  const [photoLoading, setPhotoLoading] = useState(true);
  const latestRequestId = useRef(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;
    setPhotoLoading(true);

    getEmployeePhotoPreview(id)
      .then((url) => {
        if (requestId !== latestRequestId.current) return;
        setPhotoUrl(url);
        setPhotoLoading(false);
      })
      .catch((err: unknown) => {
        if (requestId !== latestRequestId.current) return;
        console.error("[employees] get_employee_photo_preview_command failed:", err);
        setPhotoUrl(null);
        setPhotoLoading(false);
      });
  }, [id]);

  return { photoUrl, photoLoading };
}
