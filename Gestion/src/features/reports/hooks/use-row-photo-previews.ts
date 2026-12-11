import { useEffect, useRef, useState } from "react";

import { getChildPhotoPreview } from "@/features/children/api/children-api";

interface UseRowPhotoPreviewsResult {
  photoUrlsByChildId: Map<number, string | null>;
}

/**
 * Resolves the "Photo" column of the attendance report table for
 * exactly the children on the *current* page (bounded by `page_size`,
 * at most 100 — same bound already accepted for the Subscription
 * Monitoring page). Duplicated from `attendance/hooks/use-row-photo-previews.ts`,
 * same documented tradeoff every feature's own copy makes.
 */
export function useRowPhotoPreviews(childIds: number[]): UseRowPhotoPreviewsResult {
  const [photoUrlsByChildId, setPhotoUrlsByChildId] = useState<Map<number, string | null>>(new Map());
  const latestRequestId = useRef(0);

  useEffect(() => {
    const requestId = ++latestRequestId.current;

    if (childIds.length === 0) {
      setPhotoUrlsByChildId(new Map());
      return;
    }

    Promise.all(
      childIds.map((childId) =>
        getChildPhotoPreview(childId)
          .then((url) => [childId, url] as const)
          .catch((err: unknown) => {
            console.error(`[reports] get_child_photo_preview failed for child ${childId}:`, err);
            return [childId, null] as const;
          }),
      ),
    ).then((entries) => {
      if (requestId !== latestRequestId.current) return;
      setPhotoUrlsByChildId(new Map(entries));
    });
  }, [childIds.join(",")]);

  return { photoUrlsByChildId };
}
