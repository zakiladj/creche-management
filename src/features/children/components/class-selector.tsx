import { useMemo, useState } from "react";
import { Loader2, School, UserCheck } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/empty-state";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

import { useTeachersLookup } from "@/features/classes/hooks/use-teachers-lookup";

import { useAssignChildToClass } from "../hooks/use-assign-child-to-class";
import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import type { Child, ChildApiError } from "../types/child";

interface ClassSelectorProps {
  childId: number;
  /** Hides the child's own current class from the list — reassigning to the same class is a no-op. */
  excludeClassId?: number | null;
  /** Called once the child has been assigned successfully. */
  onAssigned: (child: Child) => void;
}

function toErrorMessage(error: unknown): string {
  const apiError = error as Partial<ChildApiError> | undefined;
  if (apiError?.kind === "Validation" && apiError.message) {
    return apiError.message;
  }
  return "Impossible d'assigner cette classe.";
}

/**
 * "Pick a class for this child" component (Phase 10.3), mirroring
 * `ParentSelector`'s shape: search + table with an "Assigner" button per
 * row. Unlike `ParentSelector`, the classes list is small enough
 * (`useClassesForSelection`, same non-paginated-bulk-fetch convention as
 * `useActiveTeachers`/`useTeachersLookup`) that search is filtered
 * client-side rather than round-tripping to the backend. A full class's
 * row is disabled rather than hidden — the user can see it exists and
 * why it can't be picked. Never creates or modifies a `Class` row, only
 * ever writes the child's own `class_id`.
 */
export function ClassSelector({ childId, excludeClassId, onAssigned }: ClassSelectorProps) {
  const [search, setSearch] = useState("");
  const [assigningId, setAssigningId] = useState<number | null>(null);

  const { classes, loading, error } = useClassesForSelection();
  const { teachersById } = useTeachersLookup();
  const { assignChildToClass } = useAssignChildToClass();

  const visibleItems = useMemo(() => {
    const normalizedSearch = search.trim().toLowerCase();
    return classes
      .filter((cls) => cls.id !== excludeClassId)
      .filter((cls) => (normalizedSearch ? cls.name.toLowerCase().includes(normalizedSearch) : true));
  }, [classes, excludeClassId, search]);

  async function handleAssign(classId: number) {
    if (assigningId !== null) return; // one assignment in flight at a time
    setAssigningId(classId);
    try {
      const child = await assignChildToClass(childId, classId);
      onAssigned(child);
    } catch (err) {
      console.error("[children] assign_child_to_class failed:", err);
      toast.error(toErrorMessage(err));
    } finally {
      setAssigningId(null);
    }
  }

  return (
    <div className="flex flex-col gap-3">
      <Input
        placeholder="Rechercher une classe..."
        value={search}
        onChange={(event) => setSearch(event.target.value)}
      />

      {error ? (
        <p className="text-sm text-destructive">{error}</p>
      ) : loading ? (
        <div className="flex flex-col gap-2">
          {Array.from({ length: 3 }, (_, index) => (
            <Skeleton key={index} className="h-9 w-full" />
          ))}
        </div>
      ) : visibleItems.length === 0 ? (
        <EmptyState
          icon={School}
          title="Aucune classe disponible"
          description="Créez d'abord une classe pour pouvoir y assigner cet enfant."
        />
      ) : (
        <div className="max-h-72 overflow-auto rounded-md border border-border">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Nom</TableHead>
                <TableHead>Niveau</TableHead>
                <TableHead>Enseignant(e)</TableHead>
                <TableHead>Places</TableHead>
                <TableHead className="text-right">Action</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {visibleItems.map((cls) => {
                const teacher = teachersById.get(cls.teacher_id);
                const teacherName = teacher ? `${teacher.first_name} ${teacher.last_name}` : "—";
                const isFull = cls.available_places <= 0;

                return (
                  <TableRow key={cls.id}>
                    <TableCell className="font-medium text-foreground">{cls.name}</TableCell>
                    <TableCell>{cls.level}</TableCell>
                    <TableCell>{teacherName}</TableCell>
                    <TableCell className="whitespace-nowrap">
                      {isFull ? (
                        <span className="text-destructive">🔴 Complète ({cls.capacity}/{cls.capacity})</span>
                      ) : (
                        <span className="text-success">
                          ✅ {cls.available_places}/{cls.capacity}
                        </span>
                      )}
                    </TableCell>
                    <TableCell className="text-right whitespace-nowrap">
                      <Button
                        variant="default"
                        size="sm"
                        disabled={isFull || assigningId !== null}
                        onClick={() => void handleAssign(cls.id)}
                        aria-label={`Assigner la classe ${cls.name}`}
                      >
                        {assigningId === cls.id ? (
                          <Loader2 className="size-3.5 animate-spin" />
                        ) : (
                          <UserCheck className="size-3.5" />
                        )}
                        Assigner
                      </Button>
                    </TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
        </div>
      )}
    </div>
  );
}
