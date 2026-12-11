import type { ReactNode } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { ArrowLeft, Eye, School, Users } from "lucide-react";

import { EmptyState } from "@/components/empty-state";
import { ErrorState } from "@/components/error-state";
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

import { ClassDetailCard } from "../components/class-detail-card";
import { useClass } from "../hooks/use-class";
import { useClassChildren } from "../hooks/use-class-children";
import { useTeachersLookup } from "../hooks/use-teachers-lookup";

function DetailField({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-xs font-medium text-muted-foreground">{label}</span>
      <span className="text-sm text-foreground">{value}</span>
    </div>
  );
}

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

/**
 * Read-only Class profile page ("Voir", Phase 10.2) — same structure as
 * `EmployeeDetailPage`: a back button, loading skeleton/not-found/
 * error/loaded branches driven by `useClass`, an icon header, then
 * sections: Informations de la classe (`ClassDetailCard`), Statistiques
 * (children count / available places), and — since Phase 10.3 —
 * "Enfants de la classe" (`useClassChildren`, a cross-feature import of
 * the Children API mirroring `useTeachersLookup`'s own cross-import of
 * the Employees API). This page never assigns/removes a child itself —
 * that action lives on the Child Detail page — each row only links out
 * ("Voir") to that child's own profile.
 */
export function ClassDetailPage() {
  const params = useParams<{ id: string }>();
  const classId = Number(params.id);
  const navigate = useNavigate();

  const { classItem, loading, error, notFound, reload } = useClass(classId);
  const { teachersById } = useTeachersLookup();
  const { children: classChildren, loading: classChildrenLoading } = useClassChildren(
    classItem ? classItem.id : null,
  );

  function handleBack() {
    navigate("/groups");
  }

  return (
    <div>
      <Button variant="ghost" size="sm" className="mb-3" onClick={handleBack}>
        <ArrowLeft className="size-4" />
        Retour aux classes
      </Button>

      {loading ? (
        <DetailPageSkeleton />
      ) : notFound ? (
        <div className="flex flex-col items-center gap-3">
          <EmptyState
            icon={School}
            title="Classe introuvable"
            description="Cette classe n'existe pas ou n'est plus disponible."
          />
          <Button variant="outline" size="sm" onClick={handleBack}>
            Retour aux classes
          </Button>
        </div>
      ) : error ? (
        <ErrorState
          title="Impossible de charger la fiche de la classe."
          description={error}
          onRetry={reload}
        />
      ) : classItem ? (
        <div className="flex flex-col gap-5">
          <div className="flex items-center gap-4">
            <div className="flex size-16 items-center justify-center rounded-full bg-muted">
              <School className="size-6 text-muted-foreground" />
            </div>
            <div className="flex flex-col gap-1">
              <h2 className="text-lg font-semibold text-foreground">{classItem.name}</h2>
              <span className="text-sm text-muted-foreground">
                {classItem.level} · {classItem.school_year}
              </span>
            </div>
          </div>

          <ClassDetailCard classItem={classItem} teacher={teachersById.get(classItem.teacher_id)} />

          <Card>
            <CardHeader>
              <CardTitle>Statistiques</CardTitle>
            </CardHeader>
            <CardContent className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <DetailField
                label="Nombre d'enfants"
                value={
                  <span className="inline-flex items-center gap-1.5">
                    <Users className="size-4 text-muted-foreground" />
                    {classItem.children_count}
                  </span>
                }
              />
              <DetailField label="Places disponibles" value={`${classItem.available_places} / ${classItem.capacity}`} />
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Enfants de la classe</CardTitle>
            </CardHeader>
            <CardContent>
              {classChildrenLoading ? (
                <div className="flex flex-col gap-2">
                  {Array.from({ length: 3 }, (_, index) => (
                    <Skeleton key={index} className="h-9 w-full" />
                  ))}
                </div>
              ) : classChildren.length === 0 ? (
                <EmptyState
                  icon={Users}
                  title="Aucun enfant assigné"
                  description="Assignez des enfants à cette classe depuis leur fiche."
                />
              ) : (
                <div className="overflow-auto rounded-md border border-border">
                  <Table>
                    <TableHeader>
                      <TableRow>
                        <TableHead>Nom</TableHead>
                        <TableHead>Prénom</TableHead>
                        <TableHead className="text-right">Action</TableHead>
                      </TableRow>
                    </TableHeader>
                    <TableBody>
                      {classChildren.map((child) => (
                        <TableRow key={child.id}>
                          <TableCell className="font-medium text-foreground">{child.last_name}</TableCell>
                          <TableCell>{child.first_name}</TableCell>
                          <TableCell className="text-right">
                            <Button
                              variant="outline"
                              size="sm"
                              render={<Link to={`/children/${child.id}`} />}
                              aria-label={`Voir ${child.first_name} ${child.last_name}`}
                            >
                              <Eye className="size-3.5" />
                              Voir
                            </Button>
                          </TableCell>
                        </TableRow>
                      ))}
                    </TableBody>
                  </Table>
                </div>
              )}
            </CardContent>
          </Card>
        </div>
      ) : null}
    </div>
  );
}
