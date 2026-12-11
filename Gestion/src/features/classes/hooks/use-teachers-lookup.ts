import { useEffect, useState } from "react";

import { listEmployees } from "@/features/employees/api/employees-api";
import type { Employee } from "@/features/employees/types/employee";

const MAX_TEACHERS = 100;

interface UseTeachersLookupResult {
  /** `employee_id -> Employee`, for showing a class's responsible teacher's name. */
  teachersById: Map<number, Employee>;
  loading: boolean;
}

/**
 * Fetches every `employee_type: "TEACHER"` employee — active *and*
 * inactive — for display lookups only (e.g. "Responsable" column,
 * Class Detail page). Deliberately **not** filtered to `status:
 * "ACTIVE"` (unlike `useActiveTeachers`, used for the *selectable*
 * dropdown): a class's `teacher_id` was valid at assignment time and
 * keeps pointing at that employee regardless of any later status
 * change, so display must be able to resolve it either way. If a
 * `teacher_id` isn't found here at all (the rare case of an employee's
 * `employee_type` being changed away from `TEACHER` after being
 * assigned), callers fall back to "—" rather than crashing or
 * fabricating a name.
 */
export function useTeachersLookup(): UseTeachersLookupResult {
  const [teachersById, setTeachersById] = useState<Map<number, Employee>>(new Map());
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;

    listEmployees({ employee_type: "TEACHER", page: 1, page_size: MAX_TEACHERS })
      .then((result) => {
        if (cancelled) return;
        setTeachersById(new Map(result.items.map((teacher) => [teacher.id, teacher])));
        setLoading(false);
      })
      .catch((err: unknown) => {
        if (cancelled) return;
        console.error("[classes] list_employees_command (teachers lookup) failed:", err);
        setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, []);

  return { teachersById, loading };
}
