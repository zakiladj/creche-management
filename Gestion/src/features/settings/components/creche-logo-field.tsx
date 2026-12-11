import { Camera, ImageOff, Loader2, X } from "lucide-react";

import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

interface CrecheLogoFieldProps {
  previewUrl: string | null;
  loading: boolean;
  /** Whether a *new*, not-yet-saved replacement is currently staged (controls whether "Retirer" is shown). */
  hasPendingSelection: boolean;
  onChoose: () => void;
  onRemove: () => void;
}

/**
 * Logo picker for the Crèche Settings form (Phase 10.5) — mirrors
 * `EmployeePhotoField`/`ChildPhotoField` exactly (both are off-limits
 * to import from, so this is a deliberate duplicate, the same
 * repeated tradeoff this project always makes for this kind of small
 * generic field). Only ever holds a small ephemeral preview `data:`
 * URL in memory (produced by the existing, reused
 * `read_image_preview`/`get_creche_logo_preview_command` commands) —
 * the actual file is copied, resized, and saved by Rust only after the
 * general information has been saved (see `CrecheSettingsPage`'s own
 * submit handler).
 */
export function CrecheLogoField({ previewUrl, loading, hasPendingSelection, onChoose, onRemove }: CrecheLogoFieldProps) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Logo de la crèche</CardTitle>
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
            {previewUrl ? "Remplacer le logo" : "Choisir un logo"}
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
