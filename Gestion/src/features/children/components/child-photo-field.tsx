import { Camera, ImageOff, Loader2, X } from "lucide-react";

import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

interface ChildPhotoFieldProps {
  previewUrl: string | null;
  loading: boolean;
  /** Whether a *new*, not-yet-saved replacement is currently staged (controls whether "Retirer" is shown). */
  hasPendingSelection: boolean;
  onChoose: () => void;
  onRemove: () => void;
}

/**
 * Photo picker for the child form. Only ever holds a small ephemeral
 * preview `data:` URL in memory (produced by the backend's
 * `read_image_preview` / `get_child_photo_preview` commands) — the actual
 * file is copied, resized, and saved by Rust only after the child itself
 * has been created (or, on edit, right after `update_child` succeeds).
 *
 * "Retirer" only ever clears a *pending, unsaved* replacement selection —
 * there is no backend support yet for deleting an already-saved photo, so
 * it is never offered as an action here.
 */
export function ChildPhotoField({
  previewUrl,
  loading,
  hasPendingSelection,
  onChoose,
  onRemove,
}: ChildPhotoFieldProps) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Photo de l'enfant</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-wrap items-center gap-4">
        <Avatar size="lg" className="size-16">
          {previewUrl ? <AvatarImage src={previewUrl} alt="" /> : null}
          <AvatarFallback>
            <ImageOff className="size-6 text-muted-foreground" />
          </AvatarFallback>
        </Avatar>

        <div className="flex flex-wrap items-center gap-2">
          <Button type="button" variant="outline" size="sm" onClick={onChoose} disabled={loading}>
            {loading ? <Loader2 className="size-4 animate-spin" /> : <Camera className="size-4" />}
            {previewUrl ? "Remplacer la photo" : "Choisir une photo"}
          </Button>
          {hasPendingSelection && (
            <Button type="button" variant="ghost" size="sm" onClick={onRemove} disabled={loading}>
              <X className="size-4" />
              Retirer
            </Button>
          )}
        </div>
      </CardContent>
    </Card>
  );
}
