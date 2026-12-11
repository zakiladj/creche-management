import { useEffect, useRef, useState } from "react";

import { getChildPhotoPreview } from "@/features/children/api/children-api";

interface UseRowPhotoPreviewsResult {
  photoUrlsByChildId: Map<number, string | null>;
}

/**
 * Resolves the "Photo" column of the Subscription Monitoring table
 * (Phase 10.6) for exactly the children on the *current* page (never
 * more — bounded by `page_size`, at most 100). Calls the existing
 * child-scoped `getChildPhotoPreview` once per visible child id — the
 * same cross-feature API-module import already precedented by
 * `useTeachersLookup`/`useSubscriptionPlansLookup` reading another
 * feature's API directly — rather than inventing a new bulk "photos for
 * these children" command (rule 66: photo reads stay child-scoped
 * only). A failed/missing photo for one child resolves to `null` and
 * never blocks the others.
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
            console.error(`[subscriptions] get_child_photo_preview failed for child ${childId}:`, err);
            return [childId, null] as const;
          }),
      ),
    ).then((entries) => {
      if (requestId !== latestRequestId.current) return;
      setPhotoUrlsByChildId(new Map(entries));
    });
    // `childIds` is a fresh array from the caller on every render (built
    // from the current page's rows); depending on its serialized form
    // instead of the array reference avoids re-fetching every
    // already-resolved photo whenever an unrelated part of the page
    // re-renders.
  }, [childIds.join(",")]);

  return { photoUrlsByChildId };
}
