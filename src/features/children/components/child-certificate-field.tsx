import { ExternalLink, FileText, Upload, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";

interface ChildCertificateFieldProps {
  /** The name currently shown — a pending selection's name, else the already-saved certificate's name. */
  displayFileName: string | null;
  /** Whether a *new*, not-yet-saved replacement is currently staged (controls whether "Retirer" is shown). */
  hasPendingSelection: boolean;
  /** Whether "Ouvrir" should be offered — only when editing an already-saved certificate with no pending change. */
  canOpen: boolean;
  onChoose: () => void;
  onRemove: () => void;
  onOpen?: () => void;
}

/**
 * PDF certificate picker for the child form. Never reads or holds the
 * PDF's bytes in React state — only a file path (kept until submit) and,
 * for display, a file name. "Retirer" only ever clears a *pending,
 * unsaved* replacement; there is no delete-a-saved-certificate action yet.
 */
export function ChildCertificateField({
  displayFileName,
  hasPendingSelection,
  canOpen,
  onChoose,
  onRemove,
  onOpen,
}: ChildCertificateFieldProps) {
  return (
    <div className="flex flex-col gap-1.5">
      <Label>Certificat médical</Label>
      <p className="text-xs text-muted-foreground">
        Ajoutez le certificat médical de l'enfant au format PDF.
      </p>

      {displayFileName ? (
        <div className="flex flex-wrap items-center gap-3 rounded-lg border border-input px-3 py-2">
          <FileText className="size-4 shrink-0 text-muted-foreground" />
          <span className="flex-1 truncate text-sm text-foreground">{displayFileName}</span>
          <div className="flex flex-wrap items-center gap-2">
            {canOpen && onOpen && (
              <Button type="button" variant="outline" size="sm" onClick={onOpen}>
                <ExternalLink className="size-3.5" />
                Ouvrir
              </Button>
            )}
            <Button type="button" variant="outline" size="sm" onClick={onChoose}>
              Changer le fichier
            </Button>
            {hasPendingSelection && (
              <Button type="button" variant="ghost" size="sm" onClick={onRemove}>
                <X className="size-3.5" />
                Retirer
              </Button>
            )}
          </div>
        </div>
      ) : (
        <Button type="button" variant="outline" size="sm" className="w-fit" onClick={onChoose}>
          <Upload className="size-4" />
          Choisir un fichier PDF
        </Button>
      )}
    </div>
  );
}
