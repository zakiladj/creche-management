import { Camera, ImageOff, Loader2, X } from "lucide-react";

import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

interface EmployeePhotoFieldProps {
  previewUrl: string | null;
  loading: boolean;
  /** Whether a *new*, not-yet-saved replacement is currently staged (controls whether "Retirer" is shown). */
  hasPendingSelection: boolean;
  onChoose: () => void;
  onRemove: () => void;
}

/**
 * Photo picker for the employee form — mirrors `ChildPhotoField`
 * exactly (Children's own component is off-limits to import from, so
 * this is a deliberate duplicate). Only ever holds a small ephemeral
 * preview `data:` URL in memory (produced by the existing, reused
 * `read_image_preview`/`get_employee_photo_preview_command` commands) —
 * the actual file is copied, resized, and saved by Rust only after the
 * employee itself has been created (or, on edit, right after
 * `update_employee` succeeds).
 */
export function EmployeePhotoField({
  previewUrl,
  loading,
  hasPendingSelection,
  onChoose,
  onRemove,
}: EmployeePhotoFieldProps) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Photo de l'employé</CardTitle>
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
