import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

import { useClassesForSelection } from "../hooks/use-classes-for-selection";
import { useEmployeesForSelection } from "../hooks/use-employees-for-selection";

export const ALL = "ALL" as const;
export type ClassFilterValue = number | typeof ALL;
export type EmployeeFilterValue = number | typeof ALL;

interface ScheduleFiltersProps {
  classId: ClassFilterValue;
  onClassIdChange: (value: ClassFilterValue) => void;
  employeeId: EmployeeFilterValue;
  onEmployeeIdChange: (value: EmployeeFilterValue) => void;
}

/** "Classe"/"Employé" filters for the weekly view — `Toutes les classes`/`Tous les employés` sentinels (rule 52), database-side filtering (the selected values flow straight into `list_schedule_entries_command`'s own `class_id`/`employee_id`, nothing is filtered in React). */
export function ScheduleFilters({ classId, onClassIdChange, employeeId, onEmployeeIdChange }: ScheduleFiltersProps) {
  const { classes, loading: classesLoading } = useClassesForSelection();
  const { employees, loading: employeesLoading } = useEmployeesForSelection();

  return (
    <div className="flex flex-col gap-4 sm:flex-row sm:items-end">
      <div className="flex flex-1 flex-col gap-1.5 sm:max-w-56">
        <Label htmlFor="planning-class-filter">Classe</Label>
        <Select value={String(classId)} onValueChange={(value) => onClassIdChange(value === ALL ? ALL : Number(value))}>
          <SelectTrigger id="planning-class-filter" className="w-full" disabled={classesLoading}>
            <SelectValue placeholder="Toutes les classes">
              {(raw: string) => (raw === ALL ? "Toutes les classes" : classes.find((klass) => String(klass.id) === raw)?.name ?? "Toutes les classes")}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>Toutes les classes</SelectItem>
            {classes.map((klass) => (
              <SelectItem key={klass.id} value={String(klass.id)}>
                {klass.name}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>

      <div className="flex flex-1 flex-col gap-1.5 sm:max-w-56">
        <Label htmlFor="planning-employee-filter">Employé</Label>
        <Select value={String(employeeId)} onValueChange={(value) => onEmployeeIdChange(value === ALL ? ALL : Number(value))}>
          <SelectTrigger id="planning-employee-filter" className="w-full" disabled={employeesLoading}>
            <SelectValue placeholder="Tous les employés">
              {(raw: string) => {
                if (raw === ALL) return "Tous les employés";
                const employee = employees.find((candidate) => String(candidate.id) === raw);
                return employee ? `${employee.first_name} ${employee.last_name}` : "Tous les employés";
              }}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={ALL}>Tous les employés</SelectItem>
            {employees.map((employee) => (
              <SelectItem key={employee.id} value={String(employee.id)}>
                {employee.first_name} {employee.last_name}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
    </div>
  );
}
