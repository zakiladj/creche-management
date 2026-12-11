import { useNavigate, useParams } from "react-router";
import { ArrowLeft, Eye, FileText, User } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";

import { ParentDetailCard } from "../components/parent-detail-card";
import { openParentDocument } from "../api/parent-documents-api";
import { useParent } from "../hooks/use-parent";
import { useParentDocuments } from "../hooks/use-parent-documents";
import type { ParentDocument } from "../types/parent-document";

function DetailPageSkeleton() {
  return (
    <div className="flex flex-col gap-5">
      <div className="flex items-center gap-4">
        <Skeleton className="size-16 rounded-full" />
        <div className="flex flex-col gap-2">
          <Skeleton className="h-5 w-48" />
          <Skeleton className="h-4 w-32" />
        </div>
      </div>
      {Array.from({ length: 2 }, (_, index) => (
        <Card key={index}>
          <CardContent className="flex flex-col gap-3 pt-4">
            <Skeleton className="h-4 w-full max-w-64" />
            <Skeleton className="h-4 w-full max-w-48" />
          </CardContent>
        </Card>
      ))}
    </div>
  );
}

/** Extracts a display file name from a stored `file_path`. */
function fileNameFromPath(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}

interface ParentDocumentRowProps {
  label: string;
  document: ParentDocument | undefined;
  loading: boolean;
  onOpen: (document: ParentDocument) => void;
}

/**
 * One fixed document row ("Pièce d'identité" / "Autorisation") — same
 * fixed-row-overview convention `ChildDocumentsTable` uses (rule 73):
 * always shown, regardless of whether a matching document exists yet.
 * When a document exists, its file name is shown next to a "Voir PDF"
 * button (the same literal label for both rows, per this step's spec);
 * otherwise the row shows "Aucun document ajouté" and no button at all.
 */
function ParentDocumentRow({ label, document, loading, onOpen }: ParentDocumentRowProps) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-3 border-b border-border py-3 last:border-0">
      <div className="flex items-center gap-2">
        <FileText className="size-4 shrink-0 text-muted-foreground" />
        <span className="text-sm text-foreground">{label}</span>
      </div>
      {loading ? (
        <Skeleton className="h-5 w-32" />
      ) : document ? (
        <div className="flex flex-wrap items-center gap-3">
          <span className="max-w-48 truncate text-sm text-muted-foreground">
            {fileNameFromPath(document.file_path)}
          </span>
          <Button variant="outline" size="sm" onClick={() => onOpen(document)}>
            <Eye className="size-3.5" />
            Voir PDF
          </Button>
        </div>
      ) : (
        <span className="text-sm text-muted-foreground">Aucun document ajouté</span>
      )}
    </div>
  );
}

/**
 * Read-only Parent profile page — same structure as `ChildDetailPage`: a
 * back button, then loading skeleton / not-found / error / loaded
 * branches driven by `useParent` (Step 9.6.2). The "Documents du parent"
 * section (Step 9.6.7) shows the two documents the New Parent flow (Step
 * 9.6.6) can upload — "Pièce d'identité" and "Autorisation" — fetched via
 * `useParentDocuments`, never `invoke()` directly. Opening a document
 * reuses the same OS-default-viewer mechanism as every other "open a
 * file" action in this app (PDF or image — the OS decides, not this app).
 */
export function ParentDetailPage() {
  const params = useParams<{ id: string }>();
  const parentId = Number(params.id);
  const navigate = useNavigate();

  const { parent, loading, error, notFound, reload } = useParent(parentId);
  const { documents, loading: documentsLoading, error: documentsError } = useParentDocuments(parentId);

  const identityDocument = documents.find((doc) => doc.document_type === "identity");
  const authorizationDocument = documents.find((doc) => doc.document_type === "authorization");

  function handleBack() {
    navigate("/parents");
  }

  async function handleOpenDocument(document: ParentDocument) {
    try {
      await openParentDocument(document.id);
    } catch (err) {
      console.error("[parents] openParentDocument failed:", err);
      toast.error("Impossible d'ouvrir le document.");
    }
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleBack}>
        <ArrowLeft className="size-4" />
        Retour aux parents
      </Button>

      {loading ? (
        <DetailPageSkeleton />
      ) : notFound ? (
        <div className="flex flex-col items-center gap-3">
          <EmptyState
            icon={User}
            title="Parent introuvable"
            description="Ce parent n'existe pas ou n'est plus disponible."
          />
          <Button variant="outline" size="sm" onClick={handleBack}>
            Retour aux parents
          </Button>
        </div>
      ) : error ? (
        <ErrorState
          title="Impossible de charger la fiche du parent."
          description={error}
          onRetry={reload}
        />
      ) : parent ? (
        <div className="flex flex-col gap-5">
          <div className="flex items-center gap-4">
            <Avatar size="lg" className="size-16">
              <AvatarFallback>
                <User className="size-6 text-muted-foreground" />
              </AvatarFallback>
            </Avatar>
            <div className="flex flex-col gap-1">
              <h2 className="text-lg font-semibold text-foreground">
                {parent.first_name} {parent.last_name}
              </h2>
              <span className="text-sm text-muted-foreground">{parent.phone}</span>
            </div>
          </div>

          <ParentDetailCard parent={parent} />

          <Card>
            <CardHeader>
              <CardTitle>Documents du parent</CardTitle>
            </CardHeader>
            <CardContent>
              {documentsError ? (
                <p className="text-sm text-muted-foreground">
                  Impossible de charger les documents.
                </p>
              ) : (
                <div className="flex flex-col">
                  <ParentDocumentRow
                    label="Pièce d'identité"
                    document={identityDocument}
                    loading={documentsLoading}
                    onOpen={handleOpenDocument}
                  />
                  <ParentDocumentRow
                    label="Autorisation"
                    document={authorizationDocument}
                    loading={documentsLoading}
                    onOpen={handleOpenDocument}
                  />
                </div>
              )}
            </CardContent>
          </Card>
        </div>
      ) : null}
    </div>
  );
}
