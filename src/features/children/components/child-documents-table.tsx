import { useState, type ReactNode } from "react";
import { Link } from "react-router";
import { Download, Eye, FileCheck2, FileHeart, IdCard, Loader2, UserRound } from "lucide-react";
import { toast } from "sonner";

import { AddParentDialog } from "@/features/parents/components/add-parent-dialog";
import { DissociateParentDialog } from "@/features/parents/components/dissociate-parent-dialog";
import { ReplaceParentDialog } from "@/features/parents/components/replace-parent-dialog";
import type { ChildParent, ParentRelation } from "@/features/parents/types/child-parent";
import { StatusBadge } from "@/components/status-badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import {
  openChildAttestation,
  openChildCard,
  openChildMedicalCertificate,
  saveAttestationAs,
  saveChildCardAs,
  saveMedicalCertificateAs,
} from "../api/children-api";
import type { Child } from "../types/child";

interface ChildDocumentsTableProps {
  child: Child;
  /**
   * The child's linked parent/guardian relationships (Step 9.7.1),
   * fetched by `ChildDetailPage` via `useChildParents` — this component
   * never calls `invoke()`/the Parents API itself, it only reads the
   * rows it's given, same as every other prop here.
   */
  childParents: ChildParent[];
  childParentsLoading: boolean;
  /**
   * Re-fetches `childParents`, called after any relationship-changing
   * action succeeds: an association (Step 9.7.2's `AddParentDialog`),
   * a replacement, or a dissociation (both Step 9.7.3).
   */
  onChildParentsChanged: () => void;
}

type DocumentActionId =
  | "certificate-open"
  | "certificate-save"
  | "attestation-open"
  | "attestation-save"
  | "card-open"
  | "card-save";

interface ParentRelationCellsProps {
  link: ChildParent | undefined;
  loading: boolean;
  childId: number;
  relation: ParentRelation;
  addAriaLabel: string;
  viewAriaLabel: string;
  replaceAriaLabel: string;
  dissociateAriaLabel: string;
  onChanged: () => void;
}

/**
 * Status badge + action(s) for one father/mother row (Step 9.7.1),
 * replacing the old permanently-disabled "Voir" + "Module parent à
 * venir" tooltip now that the Parents module genuinely exists: an
 * unlinked relation gets `AddParentDialog` (Step 9.7.2, offering both
 * "create new" and "associate existing"); a linked one gets "Voir" (to
 * that parent's profile) plus, as of Step 9.7.3, "Remplacer" and
 * "Dissocier" — full relationship management without ever touching the
 * `Parent`/`Child`/`ParentDocument` records themselves, only the one
 * `child_parents` row for this relation.
 */
function ParentRelationStatus({ link, loading }: { link: ChildParent | undefined; loading: boolean }) {
  if (loading) return <Skeleton className="h-5 w-24" />;
  return link ? (
    <StatusBadge status="success" label="Disponible" />
  ) : (
    <StatusBadge status="warning" label="À compléter" />
  );
}

function ParentRelationAction({
  link,
  loading,
  childId,
  relation,
  addAriaLabel,
  viewAriaLabel,
  replaceAriaLabel,
  dissociateAriaLabel,
  onChanged,
}: ParentRelationCellsProps) {
  if (loading) {
    return (
      <Button variant="outline" size="sm" disabled aria-label={addAriaLabel}>
        <Loader2 className="size-3.5 animate-spin" />
      </Button>
    );
  }
  if (link) {
    return (
      <div className="flex flex-wrap justify-end gap-2">
        <Button variant="outline" size="sm" render={<Link to={`/parents/${link.parent_id}`} />} aria-label={viewAriaLabel}>
          <Eye className="size-3.5" />
          Voir
        </Button>
        <ReplaceParentDialog
          childId={childId}
          relation={relation}
          currentLink={link}
          triggerAriaLabel={replaceAriaLabel}
          onReplaced={onChanged}
        />
        <DissociateParentDialog
          link={link}
          relation={relation}
          triggerAriaLabel={dissociateAriaLabel}
          onDissociated={onChanged}
        />
      </div>
    );
  }
  return <AddParentDialog childId={childId} relation={relation} triggerAriaLabel={addAriaLabel} onAssociated={onChanged} />;
}

/**
 * "Documents et informations" section of the Child Profile: a fixed set of
 * five rows (certificate, father/mother, attestation, card). Deliberately
 * not data-driven from a backend list — these five items are specific,
 * known features, not a dynamic collection.
 *
 * The attestation and card rows call the real PDF-generation backend
 * (regenerated on every click, so they always reflect current child data)
 * — this table is no longer a static/mock preview. As of Step 9.7.1, the
 * father/mother rows are real too, driven by `childParents` (see
 * `ParentRelationStatus`/`ParentRelationAction` above).
 */
export function ChildDocumentsTable({
  child,
  childParents,
  childParentsLoading,
  onChildParentsChanged,
}: ChildDocumentsTableProps) {
  const [pendingAction, setPendingAction] = useState<DocumentActionId | null>(null);

  const hasCertificate = !!child.medical_certificate_name;
  const fullName = `${child.first_name} ${child.last_name}`;
  const fatherLink = childParents.find((link) => link.relation === "Father");
  const motherLink = childParents.find((link) => link.relation === "Mother");

  async function runAction(action: DocumentActionId, run: () => Promise<void>, failureMessage: string) {
    if (pendingAction) return; // one document action in flight at a time
    setPendingAction(action);
    try {
      await run();
    } catch (err) {
      console.error(`[children] document action "${action}" failed:`, err);
      toast.error(failureMessage);
    } finally {
      setPendingAction(null);
    }
  }

  const actionButton = (
    id: DocumentActionId,
    label: string,
    icon: ReactNode,
    variant: "outline" | "default",
    run: () => Promise<void>,
    failureMessage: string,
    ariaLabel: string,
  ) => (
    <Button
      variant={variant}
      size="sm"
      disabled={pendingAction !== null}
      onClick={() => void runAction(id, run, failureMessage)}
      aria-label={ariaLabel}
    >
      {pendingAction === id ? <Loader2 className="size-3.5 animate-spin" /> : icon}
      {label}
    </Button>
  );

  return (
    <Card>
      <CardHeader>
        <CardTitle>Documents et informations</CardTitle>
      </CardHeader>
      <CardContent>
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead className="w-10">#</TableHead>
              <TableHead>Élément</TableHead>
              <TableHead>Statut</TableHead>
              <TableHead className="text-right">Action</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow>
              <TableCell>1</TableCell>
              <TableCell>
                <div className="flex items-center gap-2">
                  <FileHeart className="size-4 shrink-0 text-muted-foreground" />
                  Certificat médical
                </div>
              </TableCell>
              <TableCell>
                {hasCertificate ? (
                  <StatusBadge status="success" label="Disponible" />
                ) : (
                  <StatusBadge status="neutral" label="Non ajouté" />
                )}
              </TableCell>
              <TableCell className="text-right whitespace-nowrap">
                {hasCertificate ? (
                  <div className="flex justify-end gap-2">
                    {actionButton(
                      "certificate-open",
                      "Voir PDF",
                      <Eye className="size-3.5" />,
                      "outline",
                      () => openChildMedicalCertificate(child.id),
                      "Impossible d'ouvrir le document.",
                      `Voir le certificat médical de ${fullName}`,
                    )}
                    {actionButton(
                      "certificate-save",
                      "Télécharger",
                      <Download className="size-3.5" />,
                      "default",
                      () => saveMedicalCertificateAs(child.id),
                      "Impossible d'enregistrer le document.",
                      `Télécharger le certificat médical de ${fullName}`,
                    )}
                  </div>
                ) : (
                  <Button
                    variant="outline"
                    size="sm"
                    render={<Link to={`/children/${child.id}/edit`} />}
                    aria-label={`Ajouter le certificat médical de ${fullName}`}
                  >
                    Modifier la fiche
                  </Button>
                )}
              </TableCell>
            </TableRow>

            <TableRow>
              <TableCell>2</TableCell>
              <TableCell>
                <div className="flex items-center gap-2">
                  <UserRound className="size-4 shrink-0 text-muted-foreground" />
                  Informations du père
                </div>
              </TableCell>
              <TableCell>
                <ParentRelationStatus link={fatherLink} loading={childParentsLoading} />
              </TableCell>
              <TableCell className="text-right whitespace-nowrap">
                <ParentRelationAction
                  link={fatherLink}
                  loading={childParentsLoading}
                  childId={child.id}
                  relation="Father"
                  addAriaLabel={`Ajouter le père de ${fullName}`}
                  viewAriaLabel={`Voir les informations du père de ${fullName}`}
                  replaceAriaLabel={`Remplacer le père de ${fullName}`}
                  dissociateAriaLabel={`Dissocier le père de ${fullName}`}
                  onChanged={onChildParentsChanged}
                />
              </TableCell>
            </TableRow>

            <TableRow>
              <TableCell>3</TableCell>
              <TableCell>
                <div className="flex items-center gap-2">
                  <UserRound className="size-4 shrink-0 text-muted-foreground" />
                  Informations de la mère
                </div>
              </TableCell>
              <TableCell>
                <ParentRelationStatus link={motherLink} loading={childParentsLoading} />
              </TableCell>
              <TableCell className="text-right whitespace-nowrap">
                <ParentRelationAction
                  link={motherLink}
                  loading={childParentsLoading}
                  childId={child.id}
                  relation="Mother"
                  addAriaLabel={`Ajouter la mère de ${fullName}`}
                  viewAriaLabel={`Voir les informations de la mère de ${fullName}`}
                  replaceAriaLabel={`Remplacer la mère de ${fullName}`}
                  dissociateAriaLabel={`Dissocier la mère de ${fullName}`}
                  onChanged={onChildParentsChanged}
                />
              </TableCell>
            </TableRow>

            <TableRow>
              <TableCell>4</TableCell>
              <TableCell>
                <div className="flex items-center gap-2">
                  <FileCheck2 className="size-4 shrink-0 text-muted-foreground" />
                  Attestation d'inscription
                </div>
              </TableCell>
              <TableCell>
                <StatusBadge status="success" label="Disponible" />
              </TableCell>
              <TableCell className="text-right whitespace-nowrap">
                <div className="flex justify-end gap-2">
                  {actionButton(
                    "attestation-open",
                    "Voir PDF",
                    <Eye className="size-3.5" />,
                    "outline",
                    () => openChildAttestation(child.id),
                    "Impossible de générer le document PDF.",
                    `Voir l'attestation d'inscription de ${fullName}`,
                  )}
                  {actionButton(
                    "attestation-save",
                    "Télécharger",
                    <Download className="size-3.5" />,
                    "default",
                    () => saveAttestationAs(child.id),
                    "Impossible d'enregistrer le document.",
                    `Télécharger l'attestation d'inscription de ${fullName}`,
                  )}
                </div>
              </TableCell>
            </TableRow>

            <TableRow>
              <TableCell>5</TableCell>
              <TableCell>
                <div className="flex items-center gap-2">
                  <IdCard className="size-4 shrink-0 text-muted-foreground" />
                  Carte enfant
                </div>
              </TableCell>
              <TableCell>
                <StatusBadge status="success" label="Disponible" />
              </TableCell>
              <TableCell className="text-right whitespace-nowrap">
                <div className="flex justify-end gap-2">
                  {actionButton(
                    "card-open",
                    "Voir PDF",
                    <Eye className="size-3.5" />,
                    "outline",
                    () => openChildCard(child.id),
                    "Impossible de générer le document PDF.",
                    `Voir la carte de ${fullName}`,
                  )}
                  {actionButton(
                    "card-save",
                    "Télécharger",
                    <Download className="size-3.5" />,
                    "default",
                    () => saveChildCardAs(child.id),
                    "Impossible d'enregistrer le document.",
                    `Télécharger la carte de ${fullName}`,
                  )}
                </div>
              </TableCell>
            </TableRow>
          </TableBody>
        </Table>
      </CardContent>
    </Card>
  );
}
