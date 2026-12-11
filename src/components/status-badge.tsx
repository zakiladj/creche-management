import { Badge } from "@/components/ui/badge";

export type Status = "success" | "warning" | "error" | "neutral";

const statusConfig: Record<Status, { variant: "success" | "warning" | "destructive" | "secondary"; label: string }> = {
  success: { variant: "success", label: "Actif" },
  warning: { variant: "warning", label: "En attente" },
  error: { variant: "destructive", label: "Inactif" },
  neutral: { variant: "secondary", label: "Neutre" },
};

interface StatusBadgeProps {
  status: Status;
  label?: string;
}

export function StatusBadge({ status, label }: StatusBadgeProps) {
  const config = statusConfig[status];
  return <Badge variant={config.variant}>{label ?? config.label}</Badge>;
}
