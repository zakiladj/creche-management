import { useEffect, useRef, useState } from "react";

import { getChildPhotoPreview } from "@/features/children/api/children-api";

interface UseRowPhotoPreviewsResult {
  photoUrlsByChildId: Map<number, string | null>;
}

/**
 * Resolves the "Photo" column of the Manual Attendance roster table
 * for exactly the children on the current class roster (bounded by one
 * class's size, typically well under 40 — smaller than the already-
 * accepted Subscription Monitoring page's own 100-row page size).
 * Duplicated from `subscriptions/hooks/use-row-photo-previews.ts`, same
 * documented tradeoff every feature's own copy makes.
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
            console.error(`[attendance] get_child_photo_preview failed for child ${childId}:`, err);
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
