import { Component, type ReactNode } from "react";

import { ErrorState } from "@/components/error-state";

interface RouteErrorBoundaryProps {
  children: ReactNode;
}

interface RouteErrorBoundaryState {
  hasError: boolean;
}

/**
 * Minimal error boundary guarding the lazy-loaded routes added in
 * Phase 15.1 — a bare, ~20-line class component (React has no
 * functional-component equivalent for `componentDidCatch`), never a
 * third-party error-boundary library. This project had no prior error
 * -boundary pattern to reuse; this is the smallest one that still
 * satisfies "a lazy route failure must never produce a blank screen,"
 * rendering the already-existing `ErrorState` component with a simple
 * reload action rather than inventing a new error-page design.
 */
export class RouteErrorBoundary extends Component<RouteErrorBoundaryProps, RouteErrorBoundaryState> {
  state: RouteErrorBoundaryState = { hasError: false };

  static getDerivedStateFromError(): RouteErrorBoundaryState {
    return { hasError: true };
  }

  componentDidCatch(error: unknown) {
    console.error("[app] a lazy-loaded route failed to render:", error);
  }

  render() {
    if (this.state.hasError) {
      return (
        <ErrorState
          title="Impossible de charger cette page."
          description="Veuillez réessayer."
          onRetry={() => window.location.reload()}
        />
      );
    }
    return this.props.children;
  }
}
