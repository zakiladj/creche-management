import { ExternalLink, FileText, Upload, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";

interface EmployeeDocumentFieldProps {
  label: string;
  description: string;
  /** The name currently shown — a pending selection's name, else the already-saved document's name. */
  displayFileName: string | null;
  /** Whether a *new*, not-yet-saved replacement is currently staged (controls whether "Retirer" is shown). */
  hasPendingSelection: boolean;
  /** Whether "Ouvrir" should be offered — only when editing an already-saved document with no pending change. */
  canOpen: boolean;
  onChoose: () => void;
  onRemove: () => void;
  onOpen?: () => void;
}

/**
 * Generic PDF document picker for the employee form — mirrors
 * `ChildCertificateField` exactly (Children's own component is
 * off-limits to import from), parameterized by label/description so
 * one component serves both `identity_document` and `diploma` (a
 * `ParentDocumentField`-style reuse, but this one also supports
 * "Ouvrir" since — unlike `ParentForm`, which is create-only for
 * documents — `EmployeeForm` is reused for Edit too, where an
 * already-saved document can exist). Never reads or holds the PDF's
 * bytes in React state — only a file path (kept until submit) and, for
 * display, a file name.
 */
export function EmployeeDocumentField({
  label,
  description,
  displayFileName,
  hasPendingSelection,
  canOpen,
  onChoose,
  onRemove,
  onOpen,
}: EmployeeDocumentFieldProps) {
  return (
    <div className="flex flex-col gap-1.5">
      <Label>{label}</Label>
      <p className="text-xs text-muted-foreground">{description}</p>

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
