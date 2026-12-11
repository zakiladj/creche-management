import { LogOut, Search } from "lucide-react";

import { Avatar, AvatarFallback } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { ThemeToggle } from "@/components/theme-toggle";
import { NotificationBell } from "@/features/notifications/components/notification-bell";
import { useAuth } from "@/features/auth/context/auth-context";

interface AppHeaderProps {
  title: string;
}

const ROLE_LABELS: Record<string, string> = {
  ADMIN: "Administrateur",
  ASSISTANT: "Assistante",
};

function initialsOf(fullName: string): string {
  const parts = fullName.trim().split(/\s+/);
  return parts.slice(0, 2).map((part) => part[0]?.toUpperCase() ?? "").join("") || "?";
}

export function AppHeader({ title }: AppHeaderProps) {
  const { user, signOut } = useAuth();

  return (
    <header className="flex h-14 shrink-0 items-center justify-between gap-4 border-b border-border bg-background px-4">
      <h1 className="truncate text-base font-semibold text-foreground">
        {title}
      </h1>

      <div className="flex items-center gap-2">
        <div
          className="hidden items-center gap-2 rounded-md border border-input bg-muted/40 px-2.5 py-1.5 text-sm text-muted-foreground sm:flex"
          aria-hidden="true"
        >
          <Search className="size-4" />
          <span>Rechercher...</span>
        </div>

        <NotificationBell />

        <ThemeToggle />

        <div className="ml-1 flex items-center gap-2 border-l border-border pl-3">
          <Avatar size="sm">
            <AvatarFallback>{user ? initialsOf(user.full_name) : "?"}</AvatarFallback>
          </Avatar>
          <div className="hidden flex-col leading-tight md:flex">
            <span className="text-sm font-medium text-foreground">{user?.full_name ?? ""}</span>
            <span className="text-xs text-muted-foreground">{user ? ROLE_LABELS[user.role] : ""}</span>
          </div>
          <Button variant="ghost" size="icon" aria-label="Déconnexion" onClick={() => void signOut()}>
            <LogOut className="size-4" />
          </Button>
        </div>
      </div>
    </header>
  );
}
