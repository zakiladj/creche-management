import { ALL_MODULES, MODULE_LABELS } from "@/features/auth/lib/permissions";
import type { ModulePermission } from "@/features/auth/types/auth";

interface PermissionMatrixProps {
  permissions: ModulePermission[];
  onChange: (permissions: ModulePermission[]) => void;
  disabled?: boolean;
}

/**
 * The customizable Assistant access matrix — Voir/Gérer checkboxes per
 * module. Enforces "MANAGE implies VIEW" live, in the UI, as the user
 * clicks (never the only enforcement: `user_service::normalize_permissions`
 * re-applies the exact same rule on the backend regardless of what
 * this component sends). Plain native checkboxes, not a new UI
 * primitive — this project's component library has no `Checkbox` yet,
 * and one isn't worth adding for a single page.
 */
export function PermissionMatrix({ permissions, onChange, disabled }: PermissionMatrixProps) {
  function permissionFor(module: (typeof ALL_MODULES)[number]): ModulePermission {
    return permissions.find((permission) => permission.module === module) ?? { module, can_view: false, can_manage: false };
  }

  function toggle(module: (typeof ALL_MODULES)[number], field: "can_view" | "can_manage", value: boolean) {
    const next = ALL_MODULES.map((candidate) => {
      const current = permissionFor(candidate);
      if (candidate !== module) return current;
      if (field === "can_manage") {
        return { module, can_view: value ? true : current.can_view, can_manage: value };
      }
      return { module, can_view: value, can_manage: value ? current.can_manage : false };
    });
    onChange(next);
  }

  return (
    <div className="overflow-x-auto rounded-md border border-border">
      <table className="w-full text-sm">
        <thead>
          <tr className="border-b border-border bg-muted/40 text-left text-xs font-medium text-muted-foreground">
            <th className="px-3 py-2">Section</th>
            <th className="px-3 py-2 text-center">Voir</th>
            <th className="px-3 py-2 text-center">Gérer</th>
          </tr>
        </thead>
        <tbody>
          {ALL_MODULES.map((module) => {
            const permission = permissionFor(module);
            return (
              <tr key={module} className="border-b border-border last:border-0">
                <td className="px-3 py-2 font-medium text-foreground">{MODULE_LABELS[module]}</td>
                <td className="px-3 py-2 text-center">
                  <input
                    type="checkbox"
                    aria-label={`${MODULE_LABELS[module]} — Voir`}
                    checked={permission.can_view}
                    disabled={disabled}
                    onChange={(event) => toggle(module, "can_view", event.target.checked)}
                    className="size-4 accent-primary"
                  />
                </td>
                <td className="px-3 py-2 text-center">
                  <input
                    type="checkbox"
                    aria-label={`${MODULE_LABELS[module]} — Gérer`}
                    checked={permission.can_manage}
                    disabled={disabled}
                    onChange={(event) => toggle(module, "can_manage", event.target.checked)}
                    className="size-4 accent-primary"
                  />
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
