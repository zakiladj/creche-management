import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { BackupStatus, BackupVerificationReport } from "../types/backup";
import { BackupSettingsCard } from "./backup-settings-card";

/**
 * Regression test for the Restore Lifecycle Bug (2026-10-12):
 * `BackupSettingsCard` used to gate its entire "loaded" render branch
 * (including `<RestoreBackupDialog>`) on `loading || !status`.
 * `loading` becomes `true` for *every* background `reload()` too —
 * including the one the component's own window-"focus" listener
 * fires on every native-dialog close, such as the Restore dialog's
 * own "Choisir et vérifier" file picker. That unmounted
 * `RestoreBackupDialog` mid-flight, silently discarding whatever the
 * user had just picked, with no error shown — exactly the reported
 * "picker closes, dialog stays on the same step, nothing happens"
 * symptom. This test drives that exact sequence — with the reload's
 * own `getBackupStatus` call genuinely pending, not resolved on the
 * same microtask tick as `setLoading(true)`, so React actually
 * commits the intermediate "loading" render the way it does in the
 * real app's own, slower, cross-IPC round trip — and asserts the
 * verification result survives it.
 */
vi.mock("@/features/backup/api/backup-api");

import {
  getBackupStatus,
  selectBackupArchiveFile,
  verifyBackupArchive,
} from "@/features/backup/api/backup-api";

function sampleStatus(): BackupStatus {
  return {
    settings: {
      id: 1,
      auto_backup_enabled: false,
      local_destination_path: null,
      usb_destination_path: null,
      usb_identity_token: null,
      last_local_backup_at: null,
      last_usb_backup_at: null,
      usb_pending: false,
      created_at: "2026-10-12T00:00:00.000Z",
      updated_at: "2026-10-12T00:00:00.000Z",
    },
    latest_run: null,
    next_due_at: null,
    history: [],
    local_destination_available_bytes: null,
    usb_destination_available_bytes: null,
  };
}

function sampleReport(): BackupVerificationReport {
  return {
    manifest: {
      format_version: 1,
      app_version: "0.1.0",
      schema_migration_count: 18,
      created_at: "2026-10-12T00:00:00.000Z",
      entries: Array.from({ length: 34 }, (_, index) => ({
        relative_path: `media/file-${index}.jpg`,
        size: 100,
        sha256: "x",
      })),
    },
    ok: true,
    problems: [],
    total_size: 3400,
  };
}

describe("BackupSettingsCard — Restore survives a background status reload", () => {
  afterEach(() => {
    vi.resetAllMocks();
  });

  it("keeps the Restore dialog's in-flight verification result after a window-focus-triggered reload", async () => {
    vi.mocked(getBackupStatus).mockResolvedValueOnce(sampleStatus());

    let resolvePick!: (value: string | null) => void;
    vi.mocked(selectBackupArchiveFile).mockReturnValue(
      new Promise((resolve) => {
        resolvePick = resolve;
      }),
    );
    vi.mocked(verifyBackupArchive).mockResolvedValue(sampleReport());

    render(<BackupSettingsCard />);

    await screen.findByText("Créer une sauvegarde maintenant");

    fireEvent.click(screen.getByText("Restaurer une sauvegarde"));
    fireEvent.click(screen.getByText("Choisir et vérifier"));

    // The reload's own `getBackupStatus` call is deliberately left
    // genuinely pending (not resolved on the same microtask tick as
    // `setLoading(true)`) — exactly like the real app's own IPC round
    // trip — so React actually commits the intermediate "loading"
    // render in between, the same way it would for real.
    let resolveReload!: (value: BackupStatus) => void;
    vi.mocked(getBackupStatus).mockReturnValueOnce(
      new Promise((resolve) => {
        resolveReload = resolve;
      }),
    );

    // Simulates the native file dialog having just closed — this is
    // exactly what fires `BackupSettingsCard`'s own window-"focus"
    // listener in the real app, *before* the user's pick/verify
    // sequence (still pending below) has resolved.
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });

    // While the reload is still in flight, the native picker "returns"
    // the file the user actually selected, and verification completes
    // — on the *original* dialog instance, which a buggy
    // `loading || !status` gate would already have unmounted by now.
    await act(async () => {
      resolvePick("/tmp/creche-backup-test.zip");
      await Promise.resolve();
      await Promise.resolve();
    });

    // Only now does the background status reload actually resolve —
    // this is what remounts a *fresh* `RestoreBackupDialog` under the
    // old, buggy code (discarding the result above), or simply
    // re-renders the same, never-unmounted instance under the fix.
    await act(async () => {
      resolveReload(sampleStatus());
      await Promise.resolve();
    });

    await waitFor(() => {
      expect(screen.getByText("La sauvegarde est valide et complète.")).toBeInTheDocument();
    });
    expect(screen.getByText("34")).toBeInTheDocument();
    // The dialog must still be showing the verification result —
    // never silently reset back to the picker step.
    expect(screen.queryByText("Choisir et vérifier")).not.toBeInTheDocument();
  });
});
