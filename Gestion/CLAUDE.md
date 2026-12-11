# Creche Manager — Project Rules

These rules are permanent and apply to all future work on this project.

1. **Application type**: Desktop application for childcare center (crèche) management.

2. **Desktop framework**: Tauri 2.

3. **Frontend**: React + TypeScript + Vite.

4. **User interface language**: French. All visible UI text must be in French.

5. **Internal code language**: English only. All source code, file names, database names,
   variables, functions, types, interfaces, and technical comments must be written in English.
   Do not mix French and English inside internal code identifiers.

6. **Final performance target**: Windows 10/11 64-bit, Intel Core i3 4th generation, 4 GB RAM,
   500 GB mechanical HDD, 1366x768 display. The application must remain lightweight and responsive
   on this hardware, not just on the development machine.

7. **Offline-first application**. The app must not require an internet connection for normal
   daily operation, and must not fetch anything from the internet.

8. Do not introduce Electron.

9. Do not introduce a web backend or cloud database (no MySQL, MongoDB, Firebase, Supabase,
   or any external/cloud service).

10. Do not add large dependencies without a clear technical reason.

11. **Future database**: SQLite (local, embedded).

12. **Future design goal**: Modern, professional, lightweight 2026 desktop administration
    interface.

13. Before implementing future features: read this file (CLAUDE.md) and inspect the existing
    project first.

14. Do not start future phases unless explicitly requested.

## UI foundation (established in Step 2)

15. **Styling**: Tailwind CSS 4 (CSS-first config via `@theme inline` in `src/index.css`,
    no `tailwind.config.js`).

16. **Component system**: shadcn/ui generated components in `src/components/ui`, built on
    **Base UI** primitives (`@base-ui/react`, preset `base-nova`). Do not mix in another
    component/primitive library (no Radix, no MUI, no Ant Design, no Bootstrap, no Chakra UI).

17. **Icons**: Lucide React only (`lucide-react`). Do not add another icon library.

18. **Routing**: React Router (`react-router` package, v7+ unified API — `BrowserRouter`,
    `Routes`, `Route`, `Link`, `Outlet`). Route/page titles come from the single source of
    truth in `src/config/navigation.ts` (`navItems`).

19. **UI language**: French (all visible text). **Internal code language**: English only
    (files, components, props, variables) — e.g. `AppSidebar.tsx`, `StatCard.tsx`, not
    French names.

20. **Desktop-first, not responsive-web**: primary target resolution is 1366x768, no
    horizontal scrolling at that size. Larger desktop screens degrade gracefully. Do not
    build a mobile layout.

21. **Fonts**: system/native font stack only (Tailwind's default `font-sans`). Never add a
    downloaded/bundled web font (no Google Fonts, no `@fontsource*` packages).

22. **Motion**: lightweight transitions only (e.g. sidebar width transition, shadcn's
    built-in open/close animations via `tw-animate-css`). No heavy animation libraries, no
    glassmorphism, no large blur, no oversized shadows.

23. **Design tokens**: all colors are CSS variables defined in `src/index.css`
    (`:root` = light theme, `.dark` = dark theme, mapped into Tailwind via `@theme inline`).
    Tokens include `background`, `foreground`, `card`, `primary`, `secondary`, `muted`,
    `accent`, `border`, `destructive`, `success`, `warning` (plus their `-foreground`
    counterparts) and `sidebar-*`. Never hard-code a color in a component — always use a
    token/utility class (`bg-primary`, `text-muted-foreground`, etc.). Default radius is
    `0.5rem` (8px). Default primary is a calm professional blue.

24. **Theme**: light/dark/system, implemented in `src/components/theme-provider.tsx`
    (`ThemeProvider` + `useTheme`), toggled via `src/components/theme-toggle.tsx`, persisted
    to `localStorage` under the key `creche-manager-theme`. Toggling sets/removes the `.dark`
    class on `<html>` — do not introduce a second theming mechanism.

25. **Button variants**: `default` (primary), `secondary`, `outline`, `ghost`, `destructive`,
    `link` — defined once in `src/components/ui/button.tsx` via `class-variance-authority`.
    Reuse these variants; do not create one-off styled buttons.

26. **Reusable layout/UI components** (do not duplicate, extend these instead):
    `AppShell`, `AppSidebar`, `AppHeader` (`src/components/layout/`), `PageHeader`,
    `StatCard`, `ModulePlaceholder`, `EmptyState`, `ErrorState`, `StatusBadge`
    (`src/components/`). The generic `Skeleton` primitive (`src/components/ui/skeleton.tsx`)
    is the reusable loading-state pattern.

27. This phase (Step 2) built the visual/navigation shell only: mock dashboard stats,
    placeholder pages for every module. No SQLite, no CRUD, no auth, no charts, no real
    business logic yet — that is intentional and should stay that way until explicitly
    requested.

## Database (established in Step 3)

28. **Engine**: SQLite via Rust `rusqlite`, with the `bundled` feature (statically compiled
    SQLite). The client never installs SQLite separately, on Windows or otherwise. No ORM
    (no Diesel, no SeaORM) — `rusqlite` is enough for this project's needs.

29. **Location**: the database lives in the OS's **app-local data directory**
    (`tauri::path::PathResolver::app_local_data_dir()`, i.e. `%LOCALAPPDATA%\<identifier>` on
    Windows, `~/Library/Application Support/<identifier>` on macOS), under a `database/`
    subfolder, as `database/creche.sqlite`. Never inside the project source, `src/`,
    `src-tauri/`, or the install/executable directory — and never in the *roaming*
    `app_data_dir()`, since a syncing profile could corrupt an open SQLite file. The
    `database/` folder is created automatically on startup if missing; the user never
    creates it by hand. This location survives application updates/reinstalls (it is
    outside the install directory), so schema migrations — never manual edits — are the
    only supported way to evolve it.

30. **Schema changes require a migration.** Never modify the production schema by hand or
    by editing an already-shipped migration. Add a new versioned migration instead (see
    `src-tauri/src/database/migrations.rs` and `migrations/000N_*.sql`). Each migration runs
    once, inside a transaction, tracked by the `schema_migrations` table, and must never
    delete existing user data as a side effect.

31. **Access boundary**: all SQLite access belongs to the Rust backend
    (`src-tauri/src/database/`). The frontend never executes raw SQL and never receives the
    raw connection — only typed Tauri commands (added when a phase needs them) may cross the
    IPC boundary. Do not put business data in `localStorage`/IndexedDB; that remains reserved
    for trivial per-viewer UI preferences (e.g. the theme setting already using
    `localStorage`).

32. **Dates and timestamps**: date-only fields (e.g. `date_of_birth`, `enrollment_date`) are
    stored as ISO-8601 `YYYY-MM-DD` text. `created_at`/`updated_at` are stored as RFC3339 UTC
    timestamp text (generated via SQLite's own `strftime(...)`, no date/time crate needed).
    Keep this convention for every future table.

33. **Files are not BLOBs**: photos and other files (e.g. `children.photo_path`) are stored
    on disk, with only their path recorded in SQLite. Never store file contents as a SQLite
    BLOB.

34. **Pragmas** (set once, on every connection open, in
    `src-tauri/src/database/connection.rs`): `foreign_keys = ON`, `journal_mode = WAL`,
    `synchronous = NORMAL`, and a 5-second busy timeout. Do not add experimental or
    aggressive pragmas — reliability and data integrity come before raw performance.

## Backend architecture (established in Step 4A)

35. **Layering is one-directional**: `commands/` → `services/` → `repositories/` →
    `database/`. Each layer only calls the one directly below it.
    - **Commands** (`src-tauri/src/commands/`, e.g. `child_commands.rs`) are the
      application boundary: they lock the shared connection (`DbState`), deserialize
      frontend input, delegate to a service, and return a frontend-safe
      `Result<T, AppError>`. A command function must never contain a SQL string.
    - **Services** (`src-tauri/src/services/`, e.g. `child_service.rs`) own business
      rules: input validation (required fields, ISO date/calendar checks, birth date not
      in the future, gender/status parsing, pagination limits, sort-field whitelisting),
      defaulting (e.g. `status = ACTIVE`), and orchestrating repository calls. Services
      never format raw SQL strings themselves.
    - **Repositories** (`src-tauri/src/repositories/`, e.g. `child_repository.rs`) are
      the only place SQL is written: `INSERT`/`SELECT`/`UPDATE`, pagination
      (`LIMIT`/`OFFSET`), counts, and registration-number generation. Repositories take
      already-validated data and return `rusqlite::Result<T>` (not `AppError` — that
      translation happens in the service, via `From<rusqlite::Error> for AppError`).
    - **Models** (`src-tauri/src/models/`) hold the domain types shared across every
      layer (`Child`, `Gender`, `ChildStatus`, the generic `PagedResult<T>`) plus the
      `ToSql`/`FromSql` impls that map the enums to their `TEXT` representation.
    Keep this shape for every future entity (parents, groups, attendance, payments,
    employees): a `*_repository.rs`, a `*_service.rs`, a `*_commands.rs`, reusing the
    existing `DbState`/`AppError`/`PagedResult` machinery rather than inventing a
    parallel one.

36. **SQL never lives in React, and never lives directly in a Tauri command handler.**
    The frontend only calls named commands (`create_child`, `get_child`, `list_children`,
    `update_child`, `archive_child`, …) and receives typed JSON — never raw SQL, never the
    connection itself.

37. **Errors crossing the IPC boundary use `AppError`** (`src-tauri/src/error.rs`): a
    small `Validation | NotFound | Database` enum, serialized as `{ "kind", "message" }`.
    Never let a raw `rusqlite::Error`, a panic, or an `unwrap()` on a recoverable
    database/user-input operation reach the frontend; log the technical detail
    server-side (`eprintln!`) and return the clean `AppError` instead.

38. **Children (and every future entity with a lifecycle) are archived, not hard
    deleted**: `archive_child` sets `status = 'ARCHIVED'` and bumps `updated_at`. There is
    no delete command.

39. **Pagination always happens in SQLite** (`LIMIT`/`OFFSET` in the repository) — a list
    command never loads the full table into memory or ships it whole to the frontend.

40. **Sorting uses a strict column whitelist**, resolved in the repository
    (`resolve_sort_column`/`resolve_sort_direction` in `child_repository.rs`). A raw
    frontend string is never interpolated into `ORDER BY`; only a matched, static,
    trusted string from the whitelist is.

41. **Registration numbers are generated by the backend**, never supplied by the
    frontend. Format `CRE-YYYY-0001`, `YYYY` = the enrollment year. Generation looks at
    the highest existing numeric suffix for that year (`next_registration_number` in
    `child_repository.rs`), inside the same transaction as the insert — not a naive
    `COUNT(*) + 1` — so archived/historical rows can never cause a duplicate. The
    `registration_number` `UNIQUE` constraint remains the last line of defense. It is
    stable after creation: no update command changes it.

## Frontend data rules (established in Step 4B)

42. **Tauri calls are centralized in feature API modules**, e.g.
    `src/features/children/api/children-api.ts`. UI components never call
    `invoke()` directly — they call a typed function from the feature's `api/`
    module, which is the only place that knows the command name and argument
    shape. Every future feature (parents, groups, attendance, …) follows the same
    `src/features/<feature>/{api,components,pages,types,hooks,lib}` shape.

43. **React never accesses SQLite directly.** The only way data reaches the
    frontend is a named Tauri command's typed JSON response.

44. **Table pagination, search, filtering, and sorting remain database-side**,
    always. A list page sends `page`/`page_size`/`search`/`status`/`sort_by`/
    `sort_direction` to the backend and renders exactly the page it gets back —
    it never fetches "everything" and slices/sorts/filters client-side.
    TanStack Table (where used) is configured for **manual** sorting/pagination:
    it only renders columns/rows, it does not compute them. A frontend `sort_by`
    value must be one of the backend's whitelisted fields (see rule 40) — never
    invent a client-only sort key that has no backend counterpart.

45. **Business enum values remain English internally** (`"ACTIVE"`, `"MALE"`,
    …) — exactly what the Rust backend serializes/expects. Only the *displayed*
    label is translated to French, via a small `Record<EnumType, string>` map
    (e.g. `STATUS_LABELS`, `GENDER_LABELS` in
    `src/features/children/lib/child-format.ts`). Never send a French string to
    a Tauri command, and never compare against a French string in logic.

46. **Database ISO dates are formatted only for display.** `date_of_birth` /
    `enrollment_date` stay `YYYY-MM-DD` end-to-end (state, API calls, backend);
    a formatter (e.g. `formatDateFr`) converts to `DD/MM/YYYY` purely at render
    time. Never store or send the reformatted string back to the backend.

47. **Do not store derived values** such as age. `calculateAgeInYears` /
    `formatAgeFr` compute it from `date_of_birth` on every render — there is no
    `age` field in the database or in any component's state.

## Forms and mutations (established in Step 4C)

48. **Forms use React Hook Form + Zod** (`@hookform/resolvers/zod`), e.g.
    `src/features/children/schemas/child-schema.ts` +
    `src/features/children/components/child-form.tsx`. Do not add another
    form library (no Formik) or another schema library (no Yup) — reuse this
    pair for every future entity's forms.

49. **The backend remains the validation authority.** Frontend Zod schemas
    exist for fast, French, user-facing feedback only; they intentionally
    mirror only the simple checks (`required`, "not in the future", max
    length) and never try to replicate the backend's full business rules.
    A backend `AppError::Validation` response is still expected and handled
    on submit — the frontend check is a courtesy, not a guarantee.

50. **Create and Edit share one `ChildForm` component** (and this pattern
    repeats for every future entity: one `<Entity>Form`, reused by both its
    "new" and "edit" pages). Do not fork a second copy of a form for editing.

51. **Registration numbers are never entered manually anywhere in the UI.**
    A create form only shows an informational note that the backend
    generates it; there is no editable `registration_number` input, ever.

52. **Visible enum labels are French; internal enum values stay English**
    (`"MALE"`/`"FEMALE"`, `"ACTIVE"`/`"INACTIVE"`/`"ARCHIVED"`, and the
    `"ALL"` client-only filter sentinel). A `Select`'s `Value` must be given
    an explicit label-formatting function (Base UI's `Select.Value` shows
    the raw value by default, not a matched item's label) — never let a raw
    enum/sentinel string reach the screen.

53. **No double-submit.** A form's submit handler is guarded by a
    `submitting` boolean (checked at the top of the handler and used to
    disable the submit button) for the lifetime of one in-flight mutation;
    never rely on the button's `disabled` attribute alone.

54. **A successful mutation must refresh real SQLite-backed UI, never a
    locally-patched copy.** After `create_child` succeeds, the app navigates
    back to `/children`, whose `useChildrenList` hook re-fetches from
    `list_children` — the new row is never spliced into local state by hand.
    Success/error feedback uses the existing `sonner` `Toaster` (mounted
    once in `App.tsx`); errors show the backend's clean `AppError` message
    when it is a `Validation` error, and a generic French fallback
    otherwise — never a raw Rust/SQLite error string.

## Dates, photos, and sensitive fields (established in Step 4C.1)

55. **Dates are always stored as ISO `YYYY-MM-DD`**, end to end (state, API
    calls, backend, SQLite) — this does not change no matter how the user
    enters the date. The French Day/Month/Year picker
    (`src/components/shared/french-date-select.tsx`) only changes entry UX;
    it produces/consumes the same ISO string a native `<input type="date">`
    would. Do not add a calendar-grid date-picker dependency — this shared
    component is deliberately three plain `<Select>`s.

56. **`date_of_birth` never defaults to today** — a new child form starts
    with it empty, forcing an explicit Day/Month/Year choice.
    `enrollment_date` defaults to *local* today (`todayIsoDate()` in
    `child-format.ts`, built from `getFullYear`/`getMonth`/`getDate`, never
    `toISOString()`, which reads UTC and can shift the date near midnight).

57. **Child photos are files, never a SQLite BLOB or a permanently stored
    base64/Base64 string.** The frontend only ever obtains a source path via
    the native file dialog (`selectPhotoFile` in `children-api.ts`, backed
    by `@tauri-apps/plugin-dialog`) and hands it to a backend command; Rust
    alone decodes the file, resizes it, and picks the final destination
    path under `<app-local-data-dir>/media/children/<id>/profile.jpg` — the
    frontend never chooses that path. A base64 `data:` URL is allowed only
    as an ephemeral, non-persisted UI preview (`read_image_preview`,
    `photo_service::read_image_preview`), never written to disk or SQLite.

58. **Child photos are resized/re-encoded before being saved.** Longest
    side capped at 600px, re-encoded as JPEG at ~80–85 quality
    (`photo_service.rs`), regardless of the original format (JPG/PNG/WEBP
    in) or size — keeps `media/` small on the target HDD hardware. Never
    store the original, full-size upload.

59. **`allergies` and `medical_notes` are sensitive fields.** Never include
    their *value* in a log line, an `AppError` message, a console log, the
    children list table, a dashboard card, or any future QR code/print
    export — only a field *name*, generic length limit, or the fact that
    validation failed may appear in a message. Keep them in a dedicated
    "Informations médicales" form section, never merged into the general
    `notes` field (different purpose, different sensitivity).

## Row actions, View/Edit, and read-only detail pages (established in Step 5)

60. **A table's primary row actions are visible buttons, not a dropdown,
    when there are only 1–2 of them** (e.g. `ChildRowActions` in
    `children-table.tsx`: "Voir"/"Modifier"). A dropdown/overflow menu is
    only worth introducing once there are enough actions that showing them
    all inline would crowd the row — not for a small, fixed pair like this.

61. **Icon convention**: `Eye` means View, `Pencil` means Edit — reuse these
    two specific icons for those two actions everywhere they appear, rather
    than picking a different icon per feature.

62. **Color convention for actions/status**: red is reserved for
    destructive operations (Archive/Delete, not yet implemented), green is
    reserved for positive/status states (e.g. the "Actif" badge). A
    non-destructive action like "Modifier" must never borrow either color —
    it uses the standard primary (blue) or a neutral/outline button
    variant, per the existing `button.tsx` variants.

63. **`ChildForm` is shared between Create and Edit, unchanged in shape**:
    both pass it `onSubmit`/`onCancel`/`submitting`, and Edit additionally
    passes `defaultValues` (mapped from the loaded `Child` via
    `toChildFormValues` in `lib/child-form-mapper.ts`) and
    `initialPhotoPreviewUrl`. Never fork a second form component for
    editing — extend `ChildForm`'s props instead, as this step did.

64. **`registration_number` is immutable through normal Edit.** The Edit
    page loads a child, pre-fills every editable field, and calls the
    existing `update_child` command — which has no `registration_number`
    parameter at all, so there is no code path (nor a hidden/disabled
    input) through which the UI could send a different value. The same
    applies to `id` and `created_at`: never rendered as editable inputs.

65. **Medical information is restricted to the Child Profile and Edit
    pages.** `allergies`/`medical_notes` are fetched as part of the full
    `Child` record (`get_child`) but are only ever rendered in the
    "Informations médicales" section of `ChildDetailPage`/`ChildForm` —
    never added to `children-table.tsx`'s columns, the Dashboard, or any
    other summary view.

66. **A child's photo is read through a child-scoped command only**
    (`get_child_photo_preview(child_id)` in `photo_commands.rs`): it
    resolves `photo_path` from SQLite for that specific id, server-side,
    and returns a base64 preview — the frontend never supplies a
    filesystem path to read a photo, only ever a `child_id`. Do not
    introduce a generic "read this file" command.

## Medical certificate PDFs (established in Step 6)

67. **A child's medical certificate is a file, never a SQLite BLOB or a
    permanently stored base64 string.** It is copied by Rust
    (`certificate_service.rs`, `fs::copy` — never fully loaded into
    memory) to
    `<app-local-data-dir>/documents/children/<child_id>/medical-certificate.pdf`.
    The frontend only ever supplies a source path (picked via the native
    `tauri-plugin-dialog`, PDF filter) and a `child_id`; it never chooses
    or sees the destination path.

68. **SQLite stores only an internal *relative* path plus the original
    file name** (`children.medical_certificate_path`,
    `medical_certificate_name`) — unlike `photo_path` (already absolute
    from an earlier step), the certificate path is deliberately relative
    to the app-local data directory, so a `Child` sent to the frontend
    never leaks local filesystem structure. Only `medical_certificate_name`
    is safe to render; the path itself is never shown in the UI.

69. **The medical certificate is sensitive child information**, same tier
    as `allergies`/`medical_notes`: never in `children-table.tsx`, the
    Dashboard, a QR code, or a generic error/log message (only a
    validation failure or a field name may appear, never file content or
    its path). Shown only in `ChildForm`'s and `ChildDetailPage`'s
    "Informations médicales" section.

70. **PDF/certificate file access is always child-scoped, never a generic
    file command.** `import_child_medical_certificate(child_id, source_path)`
    and `open_child_medical_certificate(child_id)` both resolve the
    destination/source path from `child_id` server-side — there is no
    `open_any_file(path)`-style command, and never will be. The same
    pattern applies to any future per-entity file (photos already follow
    it; keep following it).

71. **Maximum medical certificate size is 10 MB**
    (`MAX_CERTIFICATE_SIZE_BYTES` in `certificate_service.rs`), rejected
    with a clean French-facing `AppError::Validation` before any copy is
    attempted. A PDF is validated by extension **and** its `%PDF-` file
    signature (first bytes) — never by extension alone, so a renamed
    non-PDF file is still rejected.

72. **PDF contents are never converted to base64 for permanent storage or
    for an IPC round-trip.** Unlike the photo preview (which legitimately
    needs an ephemeral `data:` URL to render an `<img>`), a PDF is never
    rendered inside the app — its file name is read directly from the
    picked path in the frontend, with no backend round-trip needed before
    save. Opening it always defers to the OS's own default PDF viewer via
    the existing `tauri-plugin-opener`.

## Child Profile documents section (established in Step 7)

73. **The Child Profile (`ChildDetailPage`) includes a "Documents et
    informations" section** (`ChildDocumentsTable`), a fixed five-row
    overview (medical certificate, father/mother placeholders, attestation
    model, child card model) — not a dynamic/backend-driven list. Reuse
    this component; do not duplicate its rows inline in the page.

74. **Parent (father/mother) information must never be invented before the
    Parents module exists.** Until then, their rows always show the
    French status "À compléter" and a disabled "Voir" button with a
    "Module parent à venir" tooltip — never placeholder/fake names, phone
    numbers, or any other invented father/mother data.

75. **The child card (`ChildCardPreview`) must never contain sensitive
    medical information.** It shows only identity/enrollment fields
    (photo, full name, registration number, date of birth, group, school
    year) — never allergies, medical notes, the medical certificate, or a
    parent's phone number, even though all of those exist on the `Child`
    record the component receives.

76. **Document/attestation templates use centralized crèche information**
    (`src/config/creche-info.ts`: `CRECHE_INFO`, `CURRENT_SCHOOL_YEAR`) —
    never retype the crèche's name/address/phone/email inline in a
    component. `CURRENT_SCHOOL_YEAR` is an explicit placeholder for a
    future Settings-owned value; keep it centralized there so replacing it
    later is a one-line change, not a search-and-replace.

77. **Document previews were originally reusable, focused React components**
    (`AttestationPreview`, `ChildCardPreview`), each driven entirely by the
    real `Child` record passed in — never a hard-coded name/date. At the
    time this step shipped, it was preview/model only: no PDF was
    generated, no PDF-rendering library had been added, and printing was
    not implemented. **Superseded in Step 8** (see the section below):
    both React components were removed and replaced by real backend PDF
    generation. This entry is kept as a historical record of the Step 7
    decision, not as a description of the current build.

78. **Visible document/status labels stay French**
    ("Disponible"/"Non ajouté"/"À compléter", "Voir"/"Voir le modèle"/"Voir
    la carte") — never an internal English/enum value. Status colors follow
    the existing convention (rule 62): success/green for "Disponible",
    warning/amber for "À compléter", neutral for "Non ajouté" — never green
    or red for a plain "Voir" action. This convention carries over unchanged
    to the real PDF actions added in Step 8 ("Voir PDF"/"Télécharger").

## Real PDF document generation (established in Step 8)

79. **Engine**: `printpdf` (default-features off, `png`+`jpeg` features only)
    generates PDFs natively in Rust; `barcoders` (default-features off,
    `std` feature) generates the registration-number barcode on the child
    card. No headless browser, no HTML-to-PDF conversion, and no
    system-installed PDF/print dependency was introduced.

80. **PDFs are generated on demand, never cached and read back.**
    `open_child_attestation`/`open_child_card`
    (`src-tauri/src/commands/pdf_commands.rs`) regenerate the PDF from the
    child's *current* SQLite data on every call
    (`pdf_service::generate_attestation_pdf` /
    `generate_child_card_pdf`), write it under
    `<app-local-data-dir>/documents/children/<child_id>/`, and hand it to
    the OS's default viewer via the existing `tauri-plugin-opener`. There
    is no "stale attestation" risk because nothing generated is ever
    treated as a persistent source of truth — the database row is.

81. **Saving a copy uses the OS's native Save dialog, never a
    frontend-chosen path.** `save_attestation_as` / `save_child_card_as` /
    `save_medical_certificate_as` regenerate (or, for the certificate,
    locate) the file server-side, then call `tauri-plugin-dialog`'s
    save-file picker and copy the result to wherever the user chose — the
    frontend only triggers the action and supplies `child_id`, exactly
    like every other per-child file command (rule 70).

82. **PDF generation stays child-scoped**, mirroring rules 66/70:
    `open_child_attestation(child_id)`, `open_child_card(child_id)`,
    `save_attestation_as(child_id)`, `save_child_card_as(child_id)` all
    resolve everything from `child_id` server-side. There is no generic
    "generate a PDF from this data" command, and never will be.

83. **Layout/rendering concerns are split into focused modules** under
    `src-tauri/src/services/pdf_service/` (`attestation.rs`, `card.rs`,
    `barcode.rs`, `image_placement.rs`, `logo.rs`, `text_layout.rs`) rather
    than one large file — keep new document types (future receipts,
    reports, etc.) split the same way instead of growing one of these
    files indefinitely.

## Health Audit cleanup (2026-09-30)

84. **Every test connection applies the same pragmas the real
    connection does.** `run_pending_migrations_for_tests`
    (`src-tauri/src/database/mod.rs`) calls `connection::configure_connection`
    before running migrations, in the same order `init` uses — so
    `foreign_keys = ON` (and the other pragmas) are active in every
    unit test, not just the production connection. Do not add a test
    helper that opens or migrates a connection without this call; a
    test's FK behavior must always match production.

85. **Do not add a mutation hook (or any other frontend/backend unit)
    ahead of a real caller "for a future feature."** Every hook must be
    wired to an actual UI action in the same change that introduces
    it. This reverses an earlier convention in this project (see the
    2026-09-29 Health Audit's "3 orphaned delete hooks" finding,
    resolved 2026-09-30 by deleting `useDeleteParent`/
    `useDeleteEmployee`/`useDeleteClass`, which had sat unconsumed
    since their own phases) — speculative, uncalled code is dead code
    until it has a caller, and is harder to trust than to rebuild later
    when the real feature is actually requested.

## Subscription Day Type + Smart Attendance Check-In/Check-Out (Phase 11.1, 2026-10-04)

86. **`subscription_plans.day_type` (`HALF_DAY`/`FULL_DAY`) is a
    distinct concept from `subscription_type`** (the billing period:
    Mensuel/Trimestriel/Semestriel/Annuel/Autre) — neither field means
    the other, and `day_type` is never repurposed to mean anything
    else later. It belongs to the **plan**, never to `children`
    directly and never duplicated onto `child_subscriptions` or
    `attendance_records` — a child's schedule type always comes from
    whichever subscription is actually active, resolved fresh, never
    stored redundantly closer to the child.

87. **A child's attendance day type is resolved through the chain
    Child → Active Child Subscription → Subscription Plan → day_type
    — never Child → Payment.** Payment/paid-amount state must never be
    consulted to decide HALF_DAY vs. FULL_DAY.

88. **"Active child subscription" for attendance means the one whose
    `[start_date, end_date]` range covers the attendance date**,
    resolved via `child_subscription_repository::find_active_subscription_for_date`
    — a deliberately different notion of "current" than the
    pre-existing `get_current_child_subscription` (which resolves "the
    most recently started one," used by the Child Profile UI and
    unchanged by this phase). Never resolve attendance's day type via
    `get_current_child_subscription` — it can return a subscription
    that is not actually active for the date in question.

89. **A child changing subscription plans over time never rewrites or
    deletes a prior `child_subscriptions` row.** Each one stays exactly
    as created; attendance recorded under an old plan keeps resolving
    against that old plan's `day_type` forever, even after the child
    moves to a new plan with a different `day_type`.

90. **`attendance_records.check_in_time` and `check_out_time` live on
    the *same* row** — one child + one date is still exactly one
    attendance record (migration 0012's own rule, unchanged). A
    barcode checkout is never a second row, never a separate
    "checkout" entity.

91. **Barcode checkout thresholds are fixed at 12:00 (HALF_DAY) and
    16:00 (FULL_DAY)**, compared as minutes-since-local-midnight
    (`CAST(strftime('%H'/'%M', 'now', 'localtime') AS INTEGER)`) —
    never by comparing human-formatted time strings. "Local" means the
    host machine's own local time, since this is an offline, on-site
    desktop app with no separate server timezone to reconcile against.

92. **A barcode scan is fully idempotent and never fabricates a day
    type.** Re-scanning an already-checked-in child before the
    threshold, or an already-checked-out child at any time, writes
    nothing and returns the existing record unchanged — never a
    duplicate row, never an overwritten `check_in_time`/`check_out_time`,
    never an error. A child with no `ACTIVE` subscription covering
    today is rejected with `AppError::Validation` — a day type is never
    guessed or defaulted on the fly.

## Stabilization (Phase 11.2, 2026-10-04)

93. **A test must never hardcode a fixed calendar date when the
    production logic it exercises compares against SQLite's own
    current clock** (`date('now')`, `strftime('..., 'now')`, etc.). Derive
    the test's date the same way, inside the test
    (`conn.query_row("SELECT date('now')", ...)` — the same pattern
    `financial_transaction_repository::tests::get_financial_statistics_reflects_todays_transactions`
    already used), not from a literal string that will quietly stop
    matching "today"/"this week"/"this month" once real time moves
    past it.

## Attendance Reports & Analytics Foundation (Phase 12.1, 2026-10-05)

94. **A report is read-only over its source domain data.** Nothing
    under `src-tauri/src/{models,repositories,services,commands}/attendance_report_*`
    or `src/features/reports/` may create, update, or delete a row in
    `attendance_records` (or any other table) — a report command may
    only ever return data, never accept a mutation. If a future report
    phase needs an export/action beyond viewing, it is a new,
    explicitly-requested capability, not an extension of an existing
    report's own read path.

95. **Attendance report filtering, sorting, and aggregation stay
    database-side**, same as every other list in this project (rule
    44): `COUNT`/`SUM(CASE WHEN ...)`/`GROUP BY` in SQLite, never a
    full table fetched into Rust or React just to count/sum/group it
    client-side.

96. **Attendance rate has exactly one canonical definition, computed
    once, backend-side**: `(present + late) / total`, as a percentage,
    `0` when `total` is `0` — `attendance_report_repository::compute_attendance_rate`
    is the only place this formula is implemented. `LATE` counts
    toward presence (the child did attend, just not on time);
    `EXCUSED` does not (the absence has a justification, but the child
    still was not physically present). Never recompute this percentage
    on the frontend, and never introduce a second formula for it
    anywhere else.

97. **A historical report resolves relationships as they stood on the
    reported date, never as they stand today.** A class breakdown uses
    each attendance record's own stored `class_id` (migration 0012),
    not a child's current class; a day-type (`HALF_DAY`/`FULL_DAY`)
    breakdown resolves the subscription that was actually `ACTIVE` on
    that specific date (`child_subscription_repository::find_active_subscription_for_date`'s
    own date-scoped semantics, or the equivalent batched correlated
    -subquery technique for many rows at once — never
    `get_current_child_subscription`, which answers a different
    question). A child who changes class or subscription plan later
    must never have past reported data silently reattributed.

98. **Reports never duplicate attendance rows into a stored aggregate
    table.** Every number in every report is computed live from the
    existing `attendance_records` table (joined with
    `children`/`classes`/`child_subscriptions`/`subscription_plans` for
    enrichment) on each request — no cache table, no snapshot table,
    no new migration for Phase 12.1. If a future phase's data volume
    or latency genuinely requires a stored aggregate, that is an
    explicit, separately-justified decision, not a default.

## Subscription & Payment Reports (Phase 12.2, 2026-10-05)

99. **Subscription and Payment reports are read-only, same guarantee as
    rule 94.** Nothing under
    `src-tauri/src/{models,repositories,services,commands}/subscription_payment_report_*`
    or the Abonnements/Paiements sections of `src/features/reports/`
    may create, update, or delete a `child_subscriptions` or
    `financial_transactions` row. Payment registration and subscription
    assignment/renewal remain exclusively owned by the `subscriptions`
    and `finance` features.

100. **Never merge the meaning of Subscription status, Payment status,
     Financial transaction type, or a Subscription Plan's day type.**
     Each stays its own independent dimension, filterable
     independently and reported independently — e.g. a `cancelled`
     subscription is its own count, never folded into `expired`; a
     `PARTIAL` payment status is never treated as `UNPAID` or `PAID`.

101. **A Payment Report's period filter always binds to
     `financial_transactions.entry_date`, never to a subscription's
     `start_date`/`end_date`.** Those are two different date axes —
     "when was this subscription active" vs. "when did this cash
     actually move" — and must never be silently substituted for one
     another in a query or in the UI's labeling.

102. **Subscription-level aggregates (expected/paid/remaining amounts,
     paid/partial/unpaid counts) are a current-state snapshot of
     `child_subscriptions`, independent of any selected period.**
     Transaction-level aggregates (`total_collected`, transaction
     counts) are genuinely period-bound, counting each
     `financial_transactions` row exactly once over the selected
     `entry_date` range. These two kinds of totals are never summed
     together or presented as the same figure — a repeated/partial
     payment on the same subscription must never be double-counted at
     the transaction level, and the subscription-level snapshot must
     never be re-scoped by a date range meant for transactions.

103. **`child_subscriptions` has no stored historical class.** Unlike
     `attendance_records.class_id` (rule 97), there is no per-subscription
     class snapshot — Subscription and Payment report class
     filtering/display always uses the child's **current**
     `children.class_id`. This is a disclosed schema limitation, not a
     bug; do not attempt to fake a historical class for these two
     reports by inferring it from attendance or any other table.

104. **A transaction-to-subscription join must gate on source type
     inside the `JOIN ... ON` clause, never in a separate `WHERE`.**
     (`JOIN child_subscriptions cs ON cs.id = ft.source_id AND
     ft.source_type = 'CHILD_SUBSCRIPTION'`) — this is the mechanism
     that prevents a `financial_transactions` row of a different
     `source_type` from spuriously joining to an unrelated
     `child_subscriptions` row that happens to share the same numeric
     `source_id`. Keep this pattern for any future report that joins
     `financial_transactions` by `source_id`.

105. **Shared period-preset resolution lives in
     `src/features/reports/lib/period-presets.ts`**
     (`resolvePeriodPreset`), covering all ten presets (Aujourd'hui,
     Hier, Date précise, Cette semaine, Semaine précédente, Semaine
     choisie, Ce mois, Mois précédent, Mois choisi, **Entre deux
     dates** — the `CUSTOM_RANGE` preset's visible label, relabeled
     from "Période personnalisée" on 2026-10-06; same `Du`/`Au`
     behavior, label text only) with a Monday→Sunday week convention.
     It is deliberately separate from Phase 12.1's own simpler
     `report-format.ts` preset logic (attendance reports are
     unaffected) — any future report needing these same ten presets
     reuses `period-presets.ts`, it is never re-implemented inline in a
     component.

## Financial Analytics + Lightweight Charts (Phase 12.3, 2026-10-06)

106. **Financial analytics are read-only, same guarantee as rules
     94/99.** Nothing under
     `src-tauri/src/{models,repositories,services,commands}/financial_report_*`
     or the Finances section of `src/features/reports/` may create,
     update, or delete a `financial_transactions` row. Payment
     registration and manual transaction entry remain exclusively
     owned by the `finance`/`subscriptions` features.

107. **`net_balance` is always `total_revenue - total_expenses`,
     computed once, backend-side** (`financial_report_repository::get_financial_report_summary`)
     — `financial_transactions.amount` is always stored positive
     (`CHECK (amount > 0)`, migration 0011) and `type`
     (`REVENUE`/`EXPENSE`) is the only sign-like dimension. Never
     negate an expense amount before summing, and never recompute this
     formula a second time anywhere else (the frontend only ever
     displays the backend's own `net_balance` field).

108. **The Financial Report includes every `financial_transactions`
     row regardless of `source_type`** — unlike Phase 12.2's Payment
     Report (which only ever surfaces `CHILD_SUBSCRIPTION`-sourced
     rows via an inner join), this report's job is "how much
     revenue/expense did the crèche record," which must include an
     `EMPLOYEE_PAYMENT`/`OTHER` row too. Every join into
     `child_subscriptions`/`children`/`subscription_plans`/`classes`
     is therefore a `LEFT JOIN`, never an inner join. A class/plan/
     day_type/child filter can still only ever match a
     `CHILD_SUBSCRIPTION`-sourced row — enforced structurally by the
     join shape itself (every other source type joins to `NULL` on
     those columns), never by special-casing a source type in
     application code.

109. **A trend chart's time bucket (daily/weekly/monthly) is chosen
     once, backend-side, from the requested range's span**
     (`financial_report_service::choose_trend_granularity`: ≤31 days →
     daily, ≤112 days → weekly, otherwise → monthly) — the frontend
     never re-derives this decision, it only renders whatever
     `granularity` the backend already returned. Every bucket in the
     requested range is always present, even with zero matching
     transactions (zero-filled, via a `WITH RECURSIVE` date/week/month
     series generated inside SQLite) — a chart must never silently
     skip a gap.

110. **Chart data is always pre-aggregated in SQLite before reaching
     React** — a chart component only ever renders the small point/
     bucket array its hook already received; it never fetches raw
     transactions and aggregates them in JavaScript, and never issues
     one IPC call per chart point. This is the same "filtering/
     sorting/aggregation stays database-side" rule (44/95) applied to
     chart data specifically.

111. **Chart.js (`chart.js` + `react-chartjs-2`) is this project's only
     charting library, and only its line/bar controllers/elements are
     registered** (`src/features/reports/lib/chart-setup.ts` —
     `Chart.register(...)` names each piece explicitly, never
     `...registerables`). Chosen over an SVG-DOM alternative (e.g.
     Recharts) specifically for canvas-based rendering's lower repaint
     cost on the target i3/4GB/mechanical-HDD hardware. Animation is
     disabled project-wide via `BASE_CHART_OPTIONS` (`animation:
     false`) — do not re-enable it for a future chart without a
     specific reason, and do not add a second chart library.

## Weekly Class Scheduling Foundation (Phase 13.1, 2026-10-06)

112. **A schedule entry stores an actual calendar date
     (`schedule_entries.schedule_date`), never a recurring weekday.**
     Same "store actual dates" convention `attendance_records.date`
     (migration 0012) already established, for the same reasons:
     straightforward historical accuracy, straightforward "selected
     week" filtering, no ambiguous recurring-weekday semantics. A
     recurring-schedule engine is a separate, not-yet-built future
     phase — do not retrofit one onto this table without a new,
     explicitly-requested migration.

113. **The Planning page (`/planning`) queries exactly one selected
     week at a time — never a full month, year, or unbounded range.**
     `list_schedule_entries_command` requires both `date_from` and
     `date_to` (never optional, unlike most other list filters in
     this project) and the frontend always resolves them via the
     week helpers in `src/features/scheduling/lib/schedule-format.ts`
     before calling it (see rule 118 for that file's own canonical
     week convention). Do not add a "load the whole year" view
     without a new, explicitly-requested phase.

114. **Two schedule entries conflict when their time ranges overlap on
     the same `schedule_date` and either share the same `class_id` or
     the same `employee_id`** — the standard half-open-interval test
     (`existing.start_time < new.end_time AND existing.end_time >
     new.start_time`, `schedule_entry_repository::find_conflicting_entries`).
     **Adjacent slots are allowed** (`09:00–10:00` followed by
     `10:00–11:00` never conflicts) — this is load-bearing business
     behavior, not an edge case to "fix" later. Conflict checking is
     backend-side only (`schedule_entry_service.rs`), never
     client-side, and an update's conflict check always excludes the
     entry's own id (an entry must never conflict with itself).

115. **`schedule_entries.employee_id` is mandatory (`NOT NULL`), and
     not restricted to `employee_type = TEACHER`** — unlike
     `classes.teacher_id`. A schedule entry's "Responsable" may be any
     currently-`ACTIVE` employee, enforced by
     `schedule_entry_service::validate_responsible_employee` (the same
     existence-then-status shape `class_service::validate_teacher`
     already established, minus the type restriction). Do not
     introduce an employee-role restriction for this field without an
     explicit new business requirement.

116. **`start_time`/`end_time` are stored as zero-padded 24-hour
     `HH:MM` text** (this project's first user-entered time-of-day
     value — `attendance_records.check_in_time`/`check_out_time` are
     RFC3339 timestamps, not a picked time), validated by
     `schedule_entry_service::parse_time_hhmm` and compared with plain
     `<`/`>` as TEXT (never converted to a number) — this only works
     because the format is always exactly zero-padded `HH:MM`; never
     store or accept a non-zero-padded or 12-hour time string in this
     column.

117. **Heavy calendar/timeline/drag-and-drop dependencies remain
     prohibited for scheduling UI without explicit need.** The weekly
     view (`src/features/scheduling/components/weekly-schedule-grid.tsx`)
     is a plain CSS grid built from existing React + Tailwind +
     shadcn/ui primitives — no FullCalendar, no drag-and-drop
     framework, no timeline library. This mirrors rule 111's own "no
     second chart library without a specific reason" stance, applied
     to scheduling UI.

## Planning Week Convention Change (2026-10-06)

118. **Planning's canonical week convention is Sunday→Saturday**
     (`schedule-format.ts::weekRangeContaining` returns
     `[Sunday, Saturday]`; `WEEKDAY_LABELS_FR` is ordered
     `["Dimanche", "Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi",
     "Samedi"]`) — **deliberately different from Reports' own
     Monday→Sunday convention** (rule 105,
     `reports/lib/period-presets.ts`, untouched by this change).
     `src/features/scheduling/lib/schedule-format.ts` was already a
     from-scratch duplicate of `period-presets.ts` (not a shared
     import — rule 105 already notes this), so the two conventions
     live in two separate files and can never drift into each other
     by accident. Never reuse `period-presets.ts`'s Monday-based week
     helpers for Planning, and never change `schedule-format.ts`'s
     Sunday-based helpers in the name of "making it consistent with
     Reports" — the two modules are allowed to disagree on this by
     design. `schedule_entries.schedule_date` itself is unaffected: it
     is always a real ISO calendar date regardless of which
     convention currently groups it into a displayed week (rule 112).

## In-App Notifications Foundation (Phase 14.1, 2026-10-06)

119. **Notifications are read-only toward every source domain.**
     `notification_service.rs`'s generator
     (`sync_subscription_expiring`/`sync_subscription_expired`/
     `sync_payment_overdue`) and `notification_repository.rs`'s own
     candidate queries only ever `SELECT` from `children`/
     `child_subscriptions`/`financial_transactions` — never `INSERT`/
     `UPDATE`/`DELETE` on any of them. Only the `notifications` table
     is ever written by this feature.

120. **Notification generation is idempotent by construction, never
     by a "check then insert" race.** Every producer's `unique_key` is
     entity-scoped (e.g. `"subscription_expiring:<child_subscription_id>"`,
     never date-scoped), and `notification_repository::insert_notification_if_absent`
     always goes through `INSERT ... ON CONFLICT(unique_key) DO
     NOTHING`, relying on the `UNIQUE` index (migration 0015) as the
     actual guarantee against duplicates — the same "the index is the
     real mechanism" precedent `idx_attendance_records_child_date`
     already established. Any future notification producer must
     follow this same entity-scoped-`unique_key` shape.

121. **`refresh_notifications` also retires stale alerts, never lets
     them linger forever.** For each producer, any existing,
     non-dismissed notification whose underlying condition no longer
     holds (the subscription was renewed, paid, or no longer in the
     expiry window) is auto-dismissed — a dismissal, never a delete.
     This keeps the foundation itself correct; it is not "escalation"
     and is not domain-specific intelligence.

122. **`is_read`/`read_at` and `dismissed_at` are two independent
     states, never conflated.** Marking a notification read never
     dismisses it; dismissing a notification never marks it read and
     never deletes the row — both are durable history. A list query
     excludes dismissed notifications by default but can always
     include them (`include_dismissed`); there is no code path that
     ever runs `DELETE FROM notifications`.

123. **No background polling for notifications, on any hardware
     tier.** Notification instances are only ever synchronized
     (`refresh_notifications`) on an explicit trigger — opening
     `/notifications`, or its own "Actualiser" button — never a
     `setInterval`/timer of any kind. The header/sidebar unread badge
     (`useUnreadNotificationCount`) refreshes once on mount and again
     only when a notification mutation fires the plain `window`
     `CustomEvent` in
     `src/features/notifications/lib/notification-events.ts` — not a
     polling loop, and not a new dependency (no state-management
     library was added to solve this).

124. **The unread count always comes from a dedicated `COUNT` query**
     (`notification_repository::count_unread_notifications`) — never
     derived from fetching a full notification list, on the backend
     or the frontend.

125. **A subscription-derived notification (`SUBSCRIPTION`/`PAYMENT`
     types this phase) is scoped to a child's *current* subscription
     only** — the same "most recently started" resolution
     `child_subscription_repository::get_current_child_subscription`
     already uses, batched via a correlated subquery
     (`notification_repository::CURRENT_SUBSCRIPTION_BASE_QUERY`).
     An old, superseded subscription a child has since renewed past
     must never also generate its own stale alert — "still relevant"
     means "is the current one," not merely "has an `ACTIVE` status
     column value."

## Planning Reminders (Phase 14.2, 2026-10-07)

126. **Planning reminders are generated only inside
     `refresh_notifications`, never by any other code path.** There is
     no second entry point, no scheduled task, and no event hook on
     Planning's own create/update/delete commands that generates a
     reminder — `schedule_entry_service.rs`/`_repository.rs`/
     `_commands.rs` remain completely unaware that Notifications
     exists. Notifications may read `schedule_entries`
     (`notification_repository::find_schedule_entries_on_date`/
     `find_schedule_entries_starting_soon`); it must never write to it.

127. **A Planning reminder's `unique_key` embeds both the
     `schedule_entry_id` and the resolved calendar date**
     (`"planning_today:<id>:<date>"`/`"planning_soon:<id>:<date>"`/
     `"planning_tomorrow:<id>:<date>"`) — deliberately different from
     the subscription producers' id-only keys (rule 125's own
     `resolve_stale`), because a Planning reminder's relevance is
     itself date-relative. This is what lets a day's rollover retire
     yesterday's "today" reminder with no special-cased "has a day
     passed?" check: the next refresh's own candidate query for
     "today" simply never produces yesterday's key again, and
     `notification_service::resolve_stale_planning` (compares full
     key strings, not a parsed id) dismisses whatever is left over.

128. **The "starting soon" threshold is one named constant,
     `notification_service::PLANNING_SOON_THRESHOLD_MINUTES` (30)** —
     never a raw `'+30 minutes'` literal inside a SQL string. Both
     window bounds are inclusive: an activity exactly at the threshold
     is "starting soon"; one already past its own `start_time` never
     is.

129. **"Starting soon" has no background polling, and is only ever as
     fresh as the last `refresh_notifications` call — this is an
     intentional, disclosed limitation, not a bug.** An activity at
     10:00, refreshed once at 08:00 and never again, will never
     produce a "starting soon" reminder before 10:00 — only the next
     actual refresh (page open or "Actualiser") evaluates the window
     against the clock at that moment. Do not "fix" this with a timer;
     the fix, if ever needed, is a deliberate, separately-justified
     future phase, not a default.

130. **The same `schedule_entry` may carry more than one simultaneous
     Planning reminder** (e.g. both its "today" and "starting soon"
     notifications at once) — these are genuinely distinct kinds with
     distinct `unique_key`s; one is never suppressed in favor of the
     other, and "stronger" (the "starting soon" `WARNING`) means
     additive, not replacing.

131. **Planning notifications carry no `entity_type`/`entity_id`**
     (both `NULL`) — `notifications.entity_type`'s `CHECK` constraint
     (migration 0015) only allows `'CHILD'`, and `schedule_entries`
     has no dedicated single-row detail route to link to regardless.
     Click-through for a `PLANNING` notification is resolved by
     `notification_type` instead
     (`notification-card.tsx::resolveNavigationTarget`), always to
     `/planning` — never by adding a new `entity_type` value, which
     would require a migration this phase deliberately avoided.

## Performance Optimization & Route-Based Code Splitting (Phase 15.1, 2026-10-07)

132. **Heavy or infrequently-opened single-route feature pages are
     lazy-loaded with `React.lazy()` + `<Suspense>`, wrapped in the
     shared `LazyRoute` helper in `App.tsx`** — currently `/reports`,
     `/planning`, `/notifications`, `/finance/transactions`. This is a
     deliberately small, named set, not a blanket split of every
     route: Children/Parents/Employees/Classes/Subscriptions/
     Attendance (the core, frequently-opened daily workflow, several
     with New/Edit/Detail siblings that would fragment badly if split
     individually) stay plain static imports, as does the small
     `CrecheSettingsPage`. Adding a new single-route feature page in
     the future should default to a static import unless it is
     either clearly heavy (pulls in a large dependency the way Charts
     does) or clearly secondary to daily operations — lazy-loading is
     the exception, not the default.

133. **`chart.js`/`react-chartjs-2` must remain outside the initial
     startup bundle.** They are only ever imported (transitively,
     through the Reports feature's own chart components) from
     `ReportsPage`, which is itself one of the `LazyRoute`-wrapped
     routes above — confirmed by inspecting the actual build output,
     not assumed. Do not add a second, eager import path for Chart.js
     (e.g. a dashboard preview chart) without re-measuring that this
     rule still holds.

134. **Do not fragment the bundle into dozens of micro-chunks for the
     target mechanical-HDD hardware.** Prefer a small number of
     meaningful, feature-level lazy chunks (one per lazy-loaded page)
     over splitting individual components, hooks, or small shared
     helpers into their own dynamic imports. A tiny shared chunk that
     Rollup extracts automatically to avoid duplicating one module
     used by two different chunks (e.g. a single shared icon) is a
     sign the splitting is working correctly, not a sign of
     over-fragmentation — do not "fix" it by forcing that module back
     into a specific chunk.

135. **Lazy routes are guarded by the existing, minimal
     `RouteErrorBoundary`/`RouteLoadingFallback` components
     (`src/components/`)** — reused by every current and future
     `LazyRoute`-wrapped route; never duplicate this pattern inline at
     a call site, and never introduce a third-party error-boundary or
     loading-skeleton library to replace them.

136. **Do not add automatic/aggressive prefetching for lazy routes.**
     `React.lazy()`'s own on-demand fetch (triggered only when a
     route is actually navigated to) is the intended behavior for this
     project's low-end-hardware target — a route's chunk should load
     when the user opens it, not speculatively in the background.

## Attendance Anomaly Alerts (Phase 15.2, 2026-10-07)

137. **Attendance anomaly alerts are deterministic, rule-based
     counting — never predictive AI, machine learning, or
     forecasting.** Each of the three rules
     (`notification_service.rs`'s `sync_attendance_frequent_absence`/
     `sync_attendance_frequent_lateness`/
     `sync_attendance_repeated_unexcused_absence`) is a plain
     `COUNT(*) >= threshold` over a fixed rolling window, computed
     entirely in SQLite
     (`notification_repository::find_children_with_frequent_attendance_status`).
     Do not introduce a scoring model, a trend/forecast, or any
     statistical technique beyond a bounded count for this feature.

138. **Every attendance-anomaly threshold and lookback window is a
     named Rust constant in `notification_service.rs`**
     (`ATTENDANCE_ABSENCE_THRESHOLD`/`_LOOKBACK_DAYS`,
     `ATTENDANCE_LATE_THRESHOLD`/`_LOOKBACK_DAYS`,
     `ATTENDANCE_UNEXCUSED_THRESHOLD`/`_LOOKBACK_DAYS`) — never a raw
     number inside the shared repository query. `ABSENT` is this
     project's only unexcused-absence status (`EXCUSED` is a separate,
     justified-absence status — `AttendanceStatus`'s own doc comment);
     the frequent-absence rule (3/7 days) and the repeated-unexcused
     -absence rule (2/7 days) deliberately read the *same* underlying
     ABSENT count at two different thresholds — a child who reaches 3
     absences will usually trigger both alerts at once. This is
     intentional, additive behavior (the same "notifications are
     additive, never mutually exclusive" precedent Planning's
     today/soon reminders already established), not a duplicate-alert
     bug.

139. **Attendance anomaly alerts are generated only inside
     `refresh_notifications`, exactly like every other producer** —
     there is no event hook on attendance create/update, no scheduled
     task, and `attendance_service.rs`/`_repository.rs`/`_commands.rs`
     remain completely unaware that Notifications exists. Notifications
     may read `attendance_records`
     (`find_children_with_frequent_attendance_status`); it must never
     write to it — confirmed by a dedicated test
     (`attendance_records_are_never_mutated_by_refresh`) that diffs the
     table's own rows before/after a refresh.

140. **A stale attendance-anomaly alert auto-dismisses the next time
     its rolling window no longer meets the threshold** — reuses the
     existing `resolve_stale` helper unchanged (no new stale
     -resolution mechanism), because every attendance `unique_key` is
     child-id-only (`"attendance_absence:<child_id>"`,
     `"attendance_late:<child_id>"`, `"attendance_unexcused:<child_id>"`),
     the same id-only shape the subscription producers already use —
     never a date-embedded key like Planning's (rule 127), since an
     attendance anomaly's relevance is tied to a rolling count, not a
     specific calendar day.

## Users, Authentication & Role-Based Access Control (Phase 16.1, 2026-10-08)

141. **Exactly two roles exist: `ADMIN` and `ASSISTANT` — there is no
     third role, and no "change role" command.** A user's role is
     fixed at creation (`user_service.rs`'s own doc comment explains
     why: it closes off an entire class of self-lockout/privilege
     -escalation edge cases, e.g. "an Admin demotes themselves," for a
     capability nothing has asked for). If a role ever needs to
     change, that is a deliberate, separately-justified future
     decision — never retrofit one onto `update_user_profile`.

142. **ADMIN always has full, unconditional access — never gated by a
     `user_permissions` row.** `auth::require_view`/`require_manage`
     both short-circuit to `Ok` the moment `role == Admin`, before
     ever touching `user_permissions`. An `ADMIN` user never has rows
     in that table at all; "give an Admin partial access" is not a
     concept this system has.

143. **ASSISTANT access is entirely decided by `user_permissions`: one
     row per module, `can_view`/`can_manage`, both independent of role
     text.** `Module` is a closed, 11-value set
     (`CHILDREN`/`PARENTS`/`EMPLOYEES`/`CLASSES`/`SUBSCRIPTIONS`/
     `ATTENDANCE`/`FINANCE`/`REPORTS`/`PLANNING`/`NOTIFICATIONS`/
     `SETTINGS`) that deliberately excludes `USERS` — user management
     is never a customizable permission row (see rule 146).

144. **`can_manage: true` always implies `can_view: true`; this is
     enforced in `user_service::normalize_permissions` on every write,
     never trusted as already-true from the frontend.** The invalid
     state `can_view: false, can_manage: true` must never be persisted
     — a module omitted from a save simply has no row (equivalent to
     both `false`), it is never represented as an explicit
     `false`/`true` pair.

145. **The one canonical Assistant default profile lives in exactly
     one place**: `models/permission.rs::default_assistant_permissions()`.
     `user_service::create_user` seeds a new Assistant from it when no
     explicit matrix is given; the Create User UI's own "pre-fill"
     step calls the same value via
     `get_default_assistant_permissions_command` — never a second,
     separately-maintained copy of these defaults anywhere, frontend
     or backend.

146. **User management (`users_commands.rs`/`user_service.rs`) is
     ADMIN-only, enforced by `auth::require_admin` as the very first
     line of every function in that file — never by hiding the
     "Utilisateurs" nav item alone.** An `ASSISTANT` cannot create a
     user, edit permissions, reset a password, or activate/deactivate
     anyone, no matter what the frontend does or doesn't render.

147. **The last active ADMIN can never be disabled — checked fresh
     against `count_active_admins` on every single
     `set_user_active(..., false)` call, never cached.** This is the
     one self-protection rule with real teeth: two active Admins may
     disable each other freely, but disabling the second-to-last one
     always succeeds and disabling the resulting last one always
     fails with a clear French validation error.

148. **Passwords are never stored, logged, or returned as plaintext —
     only an Argon2id hash (`services/auth_service.rs::hash_password`/
     `verify_password`), generated with a fresh `OsRng` salt per
     call.** Password hashing/verification happens exclusively in
     Rust; React never implements or touches a hashing algorithm.
     Login failure is always the same generic French message
     regardless of whether the username or the password was wrong, or
     the account is inactive — never reveal which.

149. **Authentication is a single, process-wide, in-memory session
     holding only a user id (`auth::AuthState`) — never a token, never
     persisted to disk, never surviving an app restart.** Every
     authorization check (`require_authenticated`/`require_admin`/
     `require_view`/`require_manage`) re-reads `role`/`is_active`/the
     permission matrix fresh from SQLite on every call via cheap,
     indexed, single/few-row lookups — there is deliberately no
     richer permission cache to invalidate, so a permission change or
     a deactivation takes effect on the affected user's very next
     command, with zero staleness window and zero extra machinery.

150. **Hiding UI is never the security boundary — it is one of four
     required layers, and the other three are backend-enforced
     regardless of what the frontend does.** Every protected Tauri
     command calls `auth::require_view`/`require_manage`/`require_admin`
     as its first real step (right after `lock_connection`), reusing
     this one canonical policy engine (`src-tauri/src/auth.rs`) —
     never a bespoke permission check duplicated inline per command.
     Typing a hidden route's URL directly, or calling a command from
     devtools, must never bypass this.

151. **A report's own `REPORTS` `VIEW` permission never substitutes
     for its source domain's permission.** The Attendance/Subscription
     /Financial report commands each additionally require
     `ATTENDANCE`/`SUBSCRIPTIONS`/`FINANCE` `VIEW` respectively (the
     Payment Report, specifically, requires `FINANCE` `VIEW` — it
     surfaces cash actually collected, the same tier as the Financial
     Report, not merely `SUBSCRIPTIONS`). The Reports page's own
     section tabs mirror this on the frontend, never rendering a
     section the user cannot actually open.

152. **Notifications filter their own content by the viewer's domain
     permissions, not just by a "Notifications" permission.** A
     `PAYMENT`-type alert requires `FINANCE` `VIEW`, `SUBSCRIPTION`
     requires `SUBSCRIPTIONS` `VIEW`, `ATTENDANCE`/`PLANNING` require
     their own matching module — enforced in SQL
     (`notification_repository::NotificationListFilter.excluded_types`),
     never filtered after the fact in Rust or React (which would
     corrupt pagination totals). The unread badge count excludes the
     exact same restricted types the list does.

## Audit Log & User Activity Tracking (Phase 16.2, 2026-10-08)

153. **Audit identity comes only from the authenticated backend
     session — never from a frontend-supplied username or user id.**
     `audit_service::record_event` takes the already-resolved
     `auth::CurrentUser` (the same value `require_view`/`require_manage`/
     `require_admin` already returned to authorize the operation) and
     re-reads that user's *current* `username`/`full_name` from
     `users` at the moment of the call to freeze as the snapshot —
     there is no parameter through which a caller could supply its own
     identity for the row, by construction.

154. **The audit log is append-only: there is no `update_audit_log`/
     `delete_audit_log` command, service function, or UI action
     anywhere, and none should ever be added.** `audit_repository.rs`
     exposes exactly `insert_audit_log`/`list_audit_logs` — nothing
     else writes to `audit_logs`.

155. **The Audit History UI (`/activity-history`, "Historique des
     activités") is ADMIN-only, both layers.** There is no
     customizable `AUDIT_LOG` entry in the Assistant permission matrix
     at all (rule 143's 11-value `Module` set deliberately excludes
     it) — `audit_service::list_audit_logs` calls `auth::require_admin`
     directly, and the frontend route is wrapped in `<RequireAdmin>`,
     the nav item `adminOnly`. Hiding the nav item is never the real
     boundary, same as every other protected surface (rule 150).

156. **Only meaningful, successful mutations are audited — never
     reads, navigation, searches, keystrokes, or idempotent no-ops.**
     Every audited command calls `audit_service::record_event` *after*
     its business service call already succeeded (never before, never
     speculatively) — a failed mutation's own `?` short-circuits
     before the audit call is ever reached. A barcode scan's own
     idempotent outcomes (`AlreadyCheckedIn`/`AlreadyCheckedOut`) are
     deliberately never audited, to avoid misleading duplicate
     history for a re-scan Phase 11.1 already treats as a no-op.

157. **Passwords, password hashes, and other secrets are never
     written to `audit_logs`, under any field.** A `PASSWORD_RESET`
     entry records only *who* reset *whose* password — never the old
     password, the new password, or a hash. Likewise, no document
     binary, medical note, or full form payload is ever stored in
     `details` — only a short, human-written summary (e.g. "Montant:
     12000 DA", "Finance: Aucun accès → Lecture"), never a serialized
     object dump.

158. **`list_audit_logs` is fully DB-side paginated and filtered
     (user/module/action/date-range/search) — the page never loads
     the full history and filters in React.** Default page size 50,
     capped at 100, same convention every other paginated list in this
     project already follows. Newest-first (`created_at DESC, id
     DESC`), a deterministic secondary order.

159. **Prior audit history must remain intact for the life of the
     application — a user's later username change, permission change,
     or deactivation must never alter or hide what their historical
     entries already say.** This is exactly what `username_snapshot`/
     `full_name_snapshot` exist for (rule 153); never resolve a
     historical actor's display name by joining the *current* `users`
     row instead of reading the stored snapshot.
