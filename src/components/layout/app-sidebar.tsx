import { Link, useLocation } from "react-router";
import { PanelLeftClose, PanelLeftOpen } from "lucide-react";

import { cn } from "@/lib/utils";
import { navItems } from "@/config/navigation";
import { Button } from "@/components/ui/button";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip";
import { useAuth } from "@/features/auth/context/auth-context";
import { canView } from "@/features/auth/lib/permissions";

interface AppSidebarProps {
  collapsed: boolean;
  onToggle: () => void;
}

/**
 * Navigation visibility is the first of the 4 defense layers this
 * phase requires (rule: hiding UI is not security, but it is still
 * one necessary layer) — an item with no `module`/`adminOnly` is
 * always shown; a `module` item needs `canView`; `adminOnly` needs
 * `role === "ADMIN"`. Every hidden item's route is still independently
 * blocked by `RouteGuard`/`RequireAdmin` if typed directly, and every
 * command it would have called is blocked by the backend regardless.
 */
export function AppSidebar({ collapsed, onToggle }: AppSidebarProps) {
  const { pathname } = useLocation();
  const { user } = useAuth();
  const visibleNavItems = navItems.filter((item) => {
    if (item.adminOnly) return user?.role === "ADMIN";
    if (item.module) return canView(user, item.module);
    return true;
  });

  return (
    <aside
      className={cn(
        "flex h-full shrink-0 flex-col border-r border-sidebar-border bg-sidebar text-sidebar-foreground transition-[width] duration-150 ease-out",
        collapsed ? "w-16" : "w-56",
      )}
    >
      <div className="flex h-14 items-center gap-2 px-3">
        <div className="flex size-8 shrink-0 items-center justify-center rounded-md bg-sidebar-primary text-sm font-semibold text-sidebar-primary-foreground">
          GC
        </div>
        {!collapsed && (
          <span className="truncate text-sm font-semibold">
            Gestion Crèche
          </span>
        )}
      </div>

      <nav className="flex flex-1 flex-col gap-0.5 overflow-y-auto px-2 py-2">
        {visibleNavItems.map((item) => {
          const isActive = pathname === item.to;
          const link = (
            <Link
              key={item.label}
              to={item.to}
              aria-current={isActive ? "page" : undefined}
              className={cn(
                "flex h-9 items-center gap-2.5 rounded-md px-2.5 text-sm font-medium transition-colors",
                isActive
                  ? "bg-sidebar-accent text-sidebar-accent-foreground"
                  : "text-sidebar-foreground/80 hover:bg-sidebar-accent/60 hover:text-sidebar-accent-foreground",
                collapsed && "justify-center px-0",
              )}
            >
              <item.icon className="size-4.5 shrink-0" />
              {!collapsed && <span className="truncate">{item.label}</span>}
            </Link>
          );

          if (!collapsed) {
            return link;
          }

          return (
            <Tooltip key={item.label}>
              <TooltipTrigger render={link} />
              <TooltipContent side="right">{item.label}</TooltipContent>
            </Tooltip>
          );
        })}
      </nav>

      <div className="flex items-center justify-between gap-2 border-t border-sidebar-border px-3 py-2">
        {!collapsed && (
          <span className="text-xs text-sidebar-foreground/60">
            Version 0.1.0
          </span>
        )}
        <Button
          variant="ghost"
          size="icon"
          className="ml-auto"
          aria-label={collapsed ? "Développer le menu" : "Réduire le menu"}
          onClick={onToggle}
        >
          {collapsed ? (
            <PanelLeftOpen className="size-4" />
          ) : (
            <PanelLeftClose className="size-4" />
          )}
        </Button>
      </div>
    </aside>
  );
}
