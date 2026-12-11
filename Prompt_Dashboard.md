# GESTION CRÈCHE
# PREMIUM EXECUTIVE DASHBOARD — MASTER IMPLEMENTATION PROMPT
## Professional Dashboard Modernization, Operational Intelligence, Analytics, Charts & Quick Actions
### STRICT DASHBOARD-ONLY IMPLEMENTATION — PRESERVE THE ENTIRE EXISTING APPLICATION

---

# 1. YOUR ROLE AND MISSION

Act as a Principal Software Architect, Senior Desktop Application Engineer, Senior React/TypeScript Engineer, Dashboard UX/UI Architect, Data Visualization Specialist, Business Intelligence Engineer, Database Performance Specialist, Quality Assurance Lead and Regression Prevention Architect with more than 20 years of professional experience.

You are working on an existing application:

**GESTION CRÈCHE**

This application is already developed, operational and functioning correctly.

THE OWNER IS SATISFIED WITH THE EXISTING APPLICATION.

Your only authorized mission is to transform the existing first-screen dashboard, **Tableau de bord**, into a premium, highly professional and operationally intelligent management dashboard.

The owner has approved the general visual direction shown in the provided reference image.

Your task is to implement this design direction using the application's ACTUAL architecture, components, business rules, database and available information.

This is not an application redesign.

This is not an invitation to change existing modules.

This is not a new application development project.

**IMPLEMENT A PROFESSIONAL DASHBOARD ONLY.**

---

# 2. NON-NEGOTIABLE SCOPE RESTRICTION

This is the most important requirement.

You MUST NOT modify the existing functionality, appearance, structure or behavior of any other application page.

Protected modules include, but are not limited to:

- Enfants.
- Parents.
- Inscriptions.
- Groupes.
- Abonnements.
- Présences.
- Planning.
- Rapports.
- Notifications.
- Paiements.
- Charges.
- Caisse.
- Employés.
- Documents.
- Sauvegardes.
- Paramètres.
- Utilisateurs.
- Historique des activités.

Also preserve:

- Authentication.
- User sessions.
- Existing roles and permissions.
- Sidebar.
- Application header.
- Global navigation.
- Theme switching.
- Global search.
- Notification system.
- Database schema and migrations.
- Financial calculations.
- Existing document generation.
- Backups and restoration.
- Existing business rules.
- Existing application settings.

The dashboard may LINK to existing modules through their existing routes.

However, it must not change those modules or reimplement their business operations.

### ALLOWED CHANGES

- Existing dashboard component(s).
- Dashboard-specific components.
- Dashboard-specific styles, if needed.
- Dashboard-specific hooks.
- Dashboard-specific types.
- Dashboard-specific read-only data aggregation.
- Dashboard-specific tests.
- Dashboard-specific localization, if the project supports localization.
- Permanent project documentation.

A narrow shared-file integration change is allowed only when technically unavoidable, and only after verifying that it does not alter any other application's behavior.

### FORBIDDEN CHANGES

- Global CSS redesign.
- Sidebar redesign.
- Header redesign.
- Existing module redesign.
- Database migration without separate authorization.
- Business logic refactoring.
- Payment logic changes.
- Cash register calculation changes.
- New authentication systems.
- Changes to existing RBAC semantics.
- Replacing existing UI libraries.
- Unrelated dependency upgrades.
- Destructive file operations.
- Modification of real customer or financial data.

If dashboard implementation requires altering an existing business module, choose a safer read-only integration approach first.

Do not expand the project scope.

---

# 3. MANDATORY PROJECT CONTEXT RECOVERY

Before editing any file, carefully read the existing project documentation:

1. `CLAUDE.md`
2. `PROJECT_STATUS.md`
3. `AI_PROJECT_CONTEXT.md`
4. `DEVELOPMENT_LOG.md`

Read these files from the ACTUAL Gestion Crèche project.

Do not import rules, source code, Git history or database assumptions from another application.

These files represent the permanent development context and architectural constraints of this particular application.

Recover:

- Actual technology stack.
- Current frontend structure.
- Actual backend architecture.
- Database structure.
- Existing dashboard implementation.
- Existing repositories and services.
- Current routing system.
- Existing design tokens.
- Existing icons.
- Existing chart libraries, if any.
- User roles.
- Financial rules.
- Attendance rules.
- Subscription rules.
- Registration rules.
- Notification rules.
- Existing test tools.
- Supported operating systems.
- Performance expectations.
- Previous development decisions.

Inspect the project itself to verify the documentation.

The actual source code is authoritative when a historical document is outdated.

### IMPORTANT

Do not overwrite permanent project knowledge.

Respect the current repository's existing instructions.

Update the documentation only with verified changes.

`DEVELOPMENT_LOG.md` must remain append-only.

---

# 4. STARTING REPOSITORY SAFETY CHECK

Before implementation:

- Inspect Git branch and HEAD.
- Inspect staged changes.
- Inspect unstaged changes.
- Inspect untracked files.
- Identify any work already in progress.
- Inventory current dashboard source files.
- Identify shared dependencies.
- Check the existing test baseline.

Do not assume the working tree is clean.

Do not discard anything.

Do not commit, push, reset, clean, stash or amend.

Do not overwrite unrelated user changes.

If uncommitted changes overlap the dashboard, inspect and preserve them carefully.

Establish an accurate baseline before proceeding.

---

# 5. VISUAL DESIGN REFERENCE

Two images are relevant:

IMAGE A:
The current Gestion Crèche dashboard screenshot.

IMAGE B:
The premium dashboard concept generated and approved during the design discussion.

IMAGE B is the primary dashboard design target.

IMAGE A is the existing application identity and integration reference.

If IMAGE B is not accessible in the Claude Code working environment, report that limitation and use the detailed design requirements in this prompt. Do not claim to have compared unavailable images.

### DESIGN TARGET

Create a dashboard with:

- Premium dark navy visual identity.
- Elegant and restrained color accents.
- Professional operational KPI cards.
- Modern data visualization.
- Refined typography.
- Clean information hierarchy.
- Sophisticated but subtle shadows.
- Consistent border radii.
- Purposeful icons.
- Balanced spacing.
- Excellent data readability.
- Compact, professional desktop layout.

Avoid excessive gradients, oversized widgets, decorative clutter and visually noisy colors.

Do not simply duplicate the reference image as a static picture.

Implement the actual functional dashboard.

---

# 6. DASHBOARD INFORMATION ARCHITECTURE

Organize the dashboard into coherent sections.

Recommended hierarchy:

A. Dashboard header.

B. Essential real-time operational KPIs.

C. Enrollment and attendance analytics.

D. Group distribution and capacity.

E. Financial summary.

F. Operational alerts and priorities.

G. Quick actions.

H. Recent registrations.

I. Recent activity.

J. Upcoming birthdays and reminders.

Each section must have a clear operational purpose.

Do not add information merely to fill space.

Prioritize what the crèche manager needs immediately after opening the application.

---

# 7. DASHBOARD HEADER

Preserve the existing main application header.

Inside the dashboard content area, display:

**Tableau de bord**

Subtitle:

**Vue d'ensemble de votre crèche**

Add a compact contextual date display.

Suggested elements:

- Today's date.
- Current reporting period.
- Optional last refresh indicator.
- Explicit refresh action when useful.

Use French formatting conventions already supported by the application.

Do not hardcode a sample date.

Use the local date correctly.

Do not claim the data is live if it is only refreshed on navigation or reload.

---

# 8. PREMIUM KPI CARDS

Create a professional responsive KPI grid.

Suggested metrics:

### KPI 1 — ENFANTS INSCRITS

Display the actual number of enrolled children according to the application's existing registration status rules.

Suggested label:

`Enfants inscrits`

Optional comparison:

`+N ce mois-ci`

Only display a growth percentage if historical data supports a valid comparison.

### KPI 2 — ENFANTS PRÉSENTS AUJOURD'HUI

Suggested label:

`Présents aujourd'hui`

Calculate from the authoritative attendance records.

Distinguish clearly between:

- Present.
- Absent.
- Not yet recorded.
- Not scheduled, if supported.

Do not automatically classify missing attendance as absence.

A percentage may be shown when the denominator is defined and valid.

### KPI 3 — GROUPES ACTIFS

Suggested label:

`Groupes actifs`

Use actual group statuses or the project's equivalent rule.

Do not invent a group status if none exists.

### KPI 4 — PAIEMENTS EN ATTENTE

Suggested label:

`Paiements en attente`

Use existing payment or subscription receivable rules.

Do not invent a new overdue-payment algorithm.

If the application distinguishes pending and overdue payments, reflect that distinction.

### KPI 5 — TAUX D'OCCUPATION

Suggested label:

`Taux d'occupation`

Use actual authorized group capacities and enrolled children.

Formula, when supported:

Occupied places / Available places × 100.

Do not confuse daily attendance percentage with occupancy percentage.

If capacities are not stored, display an honest unavailable state instead of inventing one.

### KPI 6 — NOUVELLES INSCRIPTIONS

Suggested label:

`Nouvelles inscriptions`

Show the actual number of new registrations for the selected period.

Avoid double counting renewed registrations or updated records.

### KPI DESIGN

Each KPI should include:

- Relevant icon.
- Main number.
- Clear French label.
- Optional secondary context.
- Suitable accent color.
- Consistent alignment.
- Accessible contrast.
- Optional contextual navigation.

Use blue, teal, green, violet, amber and restrained red according to meaning.

Red must represent genuine warnings, not arbitrary decoration.

All card numbers must come from real data.

---

# 9. CHART 1 — ÉVOLUTION DES INSCRIPTIONS

Implement a polished enrollment evolution chart.

Title:

`Évolution des inscriptions`

Preferred initial view:

`6 derniers mois`

Provide a practical period selector if easily supported:

- 3 months.
- 6 months.
- 12 months.

Use a professional bar or line chart, matching the approved visual direction.

### BUSINESS LOGIC

Use actual registration dates.

Determine whether the metric represents:

- New registrations per month.
- Cumulative registered children.
- Active children at month-end.

These measures are different.

Choose a precise metric consistent with available records, and label it accordingly.

If showing cumulative enrollment, account for cancellations, departures and other applicable status changes when the historical data supports them.

Do not present monthly new registrations as cumulative totals.

Avoid comparing incomplete months without clear labels.

### VISUAL REQUIREMENTS

- Clean axes.
- French month abbreviations.
- Readable tooltips.
- Consistent units.
- Restrained chart colors.
- Zero-state handling.
- No fabricated historical points.

---

# 10. CHART 2 — PRÉSENCES DE LA SEMAINE

Title:

`Présences de la semaine`

Display actual daily attendance data.

Use a professional vertical bar chart.

Show:

- Days of the selected week.
- Number of children present.
- Optional expected number, when reliably available.

A day without recorded attendance must not be silently represented as zero present if the distinction matters.

Respect actual crèche working days.

Do not assume the crèche opens on Sunday or Saturday.

Use existing schedule information or approved settings.

Avoid treating holidays and closed days as low-attendance operational failures.

Provide appropriate tooltips.

---

# 11. CHART 3 — RÉPARTITION PAR GROUPE

Title:

`Répartition par groupe`

Use a professional donut chart or compact equivalent.

For each existing group display:

- Group name.
- Actual enrolled children.
- Percentage of total.
- A consistent identifying color.

Optional:

- Capacity.
- Remaining places.
- Occupancy indicator.

Use the group names already stored in the application's database.

Do not invent:

- Les Petits.
- Les Moyens.
- Les Grands.
- Pré-scolaire.

These are only examples from the reference image.

If actual group names differ, use the real names.

Avoid duplicating children who have multiple historical group assignments.

Handle unassigned children appropriately.

---

# 12. FINANCIAL SUMMARY — RÉSUMÉ FINANCIER

Create a clear and compact financial overview.

Suggested title:

`Résumé financier du mois`

Display only existing, correctly defined financial metrics.

Potential indicators:

### ENCAISSEMENTS

Actual received payments for the selected period.

Do not equate invoices issued with money collected.

### CHARGES

Actual expenses based on the application's existing expense status and accounting rules.

Do not accidentally include cancelled or unconfirmed expenses.

### SOLDE DE CAISSE

Use the existing authoritative cash register balance calculation.

Never calculate the register balance by simply subtracting this month's expenses from this month's received payments unless that exactly matches the real cash ledger model.

Do not mix bank, card and cash payments.

Do not change any existing financial code.

### ABONNEMENTS À SURVEILLER

Display the count of subscriptions approaching expiration using existing subscription rules.

If no expiration window is defined, choose a UI-only configurable display period or document the needed rule without silently changing business semantics.

### FINANCIAL RULES

All financial widgets must:

- Respect current authenticated permissions.
- Use existing business services.
- Avoid changing source records.
- Avoid creating adjustments.
- Distinguish unpaid, paid, cancelled and other relevant states.
- Display the correct configured currency.
- Format amounts consistently.

Do not hardcode `DH`, `DA`, `€` or any other currency.

Retrieve the currency from existing project settings or established business rules.

If the authenticated user lacks financial permissions, do not load or reveal restricted financial metrics.

---

# 13. ALERTES ET PRIORITÉS

Implement a useful section:

`Alertes & actions rapides`

Display a prioritized list of actionable operational items.

Possible alerts include:

- Overdue payments.
- Unpaid subscriptions.
- Subscriptions expiring soon.
- Incomplete registrations.
- Missing required documents.
- Attendance not recorded.
- Unusual absences, only when a defined rule exists.
- Groups approaching full capacity.
- Recommended backup, based on actual backup history.

Every alert must have:

- A truthful count or relevant status.
- Clear French wording.
- Appropriate severity.
- Useful icon.
- Existing target route.
- Accessible interaction.

### ALERT SEVERITY

Use a restrained system:

- Red: urgent / critical.
- Amber: action required soon.
- Blue: informational.
- Green: completed or healthy, when meaningful.

Do not display false urgency.

Do not duplicate the notification system's state management.

Do not generate or store new notification records merely to display dashboard alerts.

### BACKUP WARNING

Do not claim a backup is overdue without inspecting the existing backup mechanism and its available timestamps.

Do not automatically create a backup during dashboard rendering.

---

# 14. QUICK ACTION BUTTONS

Create a small premium quick-action area.

Suggested actions:

`Nouvelle inscription`

`Enregistrer un paiement`

`Ajouter une présence`

Optional:

`Ajouter un enfant`

`Consulter le planning`

Use only the existing supported routes and workflows.

### STRICT RULE

These buttons must navigate to existing functionality.

Do not reimplement registration, payment or attendance forms inside the dashboard.

Do not change those workflows.

Respect the authenticated user's permissions.

Hide or disable unauthorized actions according to the existing application's UX and access-control conventions.

Do not show a functional-looking button with no implementation.

---

# 15. DERNIÈRES INSCRIPTIONS

Improve the existing dashboard registrations table.

Suggested columns:

- Enfant.
- Date d'inscription.
- N° inscription.
- Groupe.
- Action.

Use actual application records.

Show a reasonable number of recent registrations.

Prefer the existing query or service.

Order by the appropriate actual registration timestamp.

Handle ties deterministically.

Avoid N+1 database queries.

Suggested action:

`Voir`

Link to the existing authorized detail screen.

Do not create a duplicate registration-detail page.

Respect privacy and user permissions.

---

# 16. ACTIVITÉ RÉCENTE

Create a clean recent activity panel.

Title:

`Activité récente`

Reuse the existing activity history or audit source.

If available, display:

- Operation.
- Affected entity.
- Date or relative time.
- Relevant icon.
- Existing detail navigation.

Do not manufacture an audit trail from unrelated tables and present it as authoritative security activity.

Distinguish operational events from audit events.

If only recent registrations are available, label the section accurately or reuse the existing activity mechanism.

Avoid displaying confidential data to unauthorized users.

---

# 17. ANNIVERSAIRES À VENIR

Implement a small useful section:

`Anniversaires à venir`

When supported by existing child records, show:

- Child's name.
- Upcoming birthday.
- Age they will turn.
- Days remaining.

Calculate birthdays correctly for the local calendar date.

Handle:

- Year rollover.
- Leap-day birthdays according to a clearly defined policy.
- Missing or invalid birth dates.
- No upcoming birthdays.

Do not assume birthday data is available.

Do not add new personal data fields.

Limit the visible list for a compact dashboard.

Respect personal-data access permissions.

---

# 18. OPTIONAL OPERATIONAL INTELLIGENCE

After implementing the essential dashboard, evaluate whether the existing data supports one or more useful lightweight insights:

- Places disponibles.
- Groupes complets.
- Présences non saisies.
- Abonnements expirés.
- Documents manquants.
- Inscriptions à finaliser.
- Paiements échus.

Add only meaningful, supported insights.

Do not overload the dashboard.

Do not introduce new modules.

Do not duplicate every report in the application.

The dashboard should summarize and direct the user to the appropriate existing page.

---

# 19. DATA ACCESS ARCHITECTURE

Before implementing new data access, inspect:

- Existing dashboard queries.
- Existing services.
- Existing repositories.
- Existing Tauri or backend commands.
- Existing API contracts.
- Database indexes.
- Available authorization controls.

Prefer existing read-only services.

If existing services are insufficient, create narrowly scoped dashboard-specific READ-ONLY aggregation methods.

### CRITICAL RESTRICTIONS

Do not modify:

- Existing financial calculation services.
- Payment mutations.
- Enrollment mutations.
- Attendance mutations.
- Cash register writes.
- Subscription write rules.
- Existing schema relationships.

Do not add a migration merely for reporting.

If a new index or migration would materially improve dashboard performance, document the proposal instead of applying it without authorization.

### QUERY PRINCIPLES

- Aggregate in the data layer where practical.
- Return only required fields.
- Use bounded result sets.
- Avoid loading every child, payment and attendance event into the frontend.
- Avoid repeated full-table scans.
- Avoid N+1 queries.
- Avoid synchronous expensive work in the UI thread.
- Keep resource usage appropriate for desktop operation.

---

# 20. REAL DATA ONLY — ABSOLUTELY NO MOCK METRICS

The reference design contains illustrative numbers.

They are NOT authoritative project data.

Do not hardcode example values such as:

- 11 registered children.
- 8 present.
- 73% occupancy.
- 12,500 in monthly revenue.
- 3,200 in expenses.
- 9,300 cash balance.

Do not copy sample chart values.

Do not invent pending payments, absences, birthdays or alerts.

Use actual verified data.

If a metric is unavailable:

- Display an appropriate unavailable state.
- Or omit it if doing so improves clarity.

Never silently replace missing values with attractive fictional data.

Tests may use fixtures, but production UI must use real sources.

---

# 21. PROFESSIONAL CHART IMPLEMENTATION

Inspect the existing dependency list before selecting a chart implementation.

Prefer an existing chart library if suitable.

If no suitable chart library exists, evaluate a lightweight, maintained, React-compatible solution.

Any new dependency must be justified in terms of:

- Bundle size.
- CPU usage.
- RAM usage.
- Accessibility.
- Offline compatibility.
- Desktop compatibility.
- Maintenance status.

Avoid adding a large analytics framework.

Charts must provide:

- Proper legends.
- Clear axes.
- Readable labels.
- Tooltips where useful.
- Loading states.
- Empty states.
- Responsive sizing.
- Keyboard/accessibility considerations.
- Reduced-motion compatibility.

Do not animate large datasets continuously.

Avoid visual effects that cause unnecessary rerenders.

---

# 22. DESIGN SYSTEM AND ICONOGRAPHY

Reuse the existing project's design system.

Preserve:

- Existing fonts.
- Existing border-radius conventions.
- Existing spacing.
- Existing dark theme.
- Existing light theme if supported.
- Existing button components.
- Existing icon system.
- Existing interactive states.

Prefer existing icons rather than installing a second icon library.

Use consistent icon semantics.

### COLOR DIRECTION

Suggested accents:

- Blue for enrollment.
- Teal/green for attendance.
- Violet for group analytics.
- Amber for pending actions.
- Cyan for capacity/occupancy.
- Rose/red for genuine warning conditions.

Colors must remain consistent with the app's approved palette.

Do not redesign the application-wide color system.

Dashboard-specific styling must not leak into other screens.

---

# 23. RESPONSIVE DESKTOP LAYOUT

The dashboard is the main desktop landing page.

It must be comfortable at the application's actual supported window sizes.

Test at minimum:

- 1920×1080.
- 1600×900.
- 1366×768.
- 1280×720.
- Any smaller minimum window size already supported by the project.

Preserve the existing sidebar and header.

Do not shrink everything simply to fit all cards in one viewport.

Vertical scrolling is acceptable.

Horizontal overflow should be avoided.

Suggested adaptive layout:

Wide desktop:
- Multiple KPI cards in a row.
- Three-column chart section where space permits.
- Balanced lower panels.

Medium desktop:
- Reflow KPI cards.
- Reduce chart columns.
- Stack lower panels when necessary.

Small desktop:
- Readable charts.
- Accessible actions.
- No clipped labels.
- No overlapping controls.

Respect the existing application window constraints.

---

# 24. PERFORMANCE REQUIREMENTS

The dashboard must feel responsive when opened immediately after application startup.

### PERFORMANCE PRINCIPLES

- Prioritize first meaningful render.
- Keep database calls bounded.
- Minimize unnecessary concurrent heavy queries.
- Avoid loading full histories.
- Prevent repeated requests during rerenders.
- Avoid unnecessary chart reinitialization.
- Use memoization where it has measurable value.
- Avoid memory leaks.
- Ensure asynchronous loading and cancellation are handled correctly.
- Avoid repeated network-like polling in an offline application.

Never block the first render on expensive secondary widgets if progressive loading is possible.

### PERFORMANCE VERIFICATION

Measure and report:

- Dashboard data-loading time.
- Number of backend calls.
- Slowest data aggregation.
- Render behavior.
- Chart performance with representative dataset sizes.
- Memory concerns.
- Behavior on a mechanical HDD where applicable.

Use the project's actual documented hardware target.

If the project targets an older Core i3, 4 GB RAM and a 500 GB HDD, preserve that target explicitly.

Do not claim hardware measurements were performed unless actually tested.

---

# 25. PERMISSIONS AND INFORMATION SECURITY

Inspect the current authentication and authorization implementation.

Respect the actual user roles.

Dashboard metrics must never bypass existing access controls.

### EXAMPLES

A user without financial reporting permission should not receive:

- Monthly revenue.
- Expense totals.
- Sensitive cash balances.
- Protected financial analytics.

A user without child-record access should not receive sensitive child details through dashboard API responses.

Frontend hiding is insufficient.

Read-only dashboard aggregation commands must enforce authorization at the trusted backend boundary where applicable.

Do not create an unrestricted dashboard endpoint that combines all sensitive data for every authenticated user.

Do not modify the current RBAC model.

Do not invent new permission names unless necessary and explicitly compatible with existing architecture.

---

# 26. DASHBOARD LOADING STATES

Each major section must have a professional loading behavior.

Use the application's existing skeleton or loading components where possible.

Avoid flashing incorrect zero values during loading.

Distinguish:

- Loading.
- Empty data.
- Restricted access.
- Actual zero.
- Error.
- Unavailable metric.

One failed widget should not necessarily prevent all other dashboard sections from rendering.

Provide clear retry behavior where appropriate.

---

# 27. EMPTY STATES AND ERROR HANDLING

Handle:

- No children.
- No registrations.
- No attendance recorded.
- No groups.
- No group capacities.
- No subscriptions.
- No payments.
- No expenses.
- No activity history.
- No birthdays.
- Database read failure.
- Invalid reporting periods.
- Unauthorized metric access.

Empty states must be professional and helpful.

Do not display misleading charts based on placeholder values.

Do not expose internal database errors or sensitive paths in the UI.

---

# 28. OPERATIONAL CONSISTENCY AND REFRESH POLICY

Define a reliable dashboard refresh strategy.

Requirements:

- Newly created registrations should appear after an appropriate refresh.
- Attendance changes should update dashboard figures.
- Financial metrics should reflect committed records.
- Cancelled operations should not remain incorrectly counted.
- Returning to the dashboard should not necessarily reuse indefinitely stale information.

Prefer explicit cache invalidation or efficient on-navigation refresh according to existing architecture.

Avoid unnecessary polling.

Do not modify existing business actions merely to update the dashboard.

---

# 29. FINANCIAL AND REGISTRATION INVARIANTS

Verify that dashboard indicators preserve the underlying application's business meaning.

Examples:

A confirmed payment is not the same as an issued invoice.

A cancelled expense must not be counted as an active paid expense.

An inactive child may not count as currently enrolled.

An attendance record is not the same as a planned attendance slot.

A group assignment history is not the same as the child's current group.

An unpaid subscription is not necessarily an overdue debt.

A daily cash balance is not necessarily monthly profit.

Do not substitute convenient calculations for the established business definitions.

Document the formula for each displayed KPI.

---

# 30. IMPLEMENTATION ARCHITECTURE

Organize code into focused dashboard components.

Potential components, subject to the existing repository conventions:

- DashboardHeader.
- DashboardKpiGrid.
- DashboardKpiCard.
- EnrollmentTrendChart.
- WeeklyAttendanceChart.
- GroupDistributionChart.
- FinancialSummary.
- DashboardAlerts.
- DashboardQuickActions.
- RecentRegistrations.
- RecentActivity.
- UpcomingBirthdays.
- DashboardEmptyState.

Avoid creating unnecessary abstraction layers.

Use existing hooks, types and components where possible.

Keep the dashboard maintainable and testable.

Avoid a single enormous dashboard component with hundreds of unrelated calculations.

Avoid excessive file fragmentation for trivial UI elements.

---

# 31. STRICT REGRESSION PROTECTION

The existing application works correctly.

That baseline must be protected.

Before implementation:

1. Identify the existing dashboard tests.
2. Identify the integration boundaries.
3. Record existing relevant checks.
4. Inspect shared components and routing.
5. Establish the smallest safe modification scope.

After implementation verify:

- Existing sidebar unchanged.
- Existing header unchanged.
- Existing menus unchanged.
- Existing routes unchanged except dashboard-owned behavior.
- Existing registration forms unchanged.
- Existing payments unchanged.
- Existing charges unchanged.
- Existing cash logic unchanged.
- Existing subscription logic unchanged.
- Existing attendance workflows unchanged.
- Existing user accounts unchanged.
- Existing permissions unchanged.
- Existing backup behavior unchanged.

Use targeted regression tests.

Do not rewrite stable application modules.

---

# 32. REQUIRED DASHBOARD TEST MATRIX

Create meaningful automated tests for:

1. Registered children count.
2. Present children count.
3. Missing attendance state.
4. Active groups count.
5. Pending payments count.
6. Occupancy calculation.
7. Unknown capacity handling.
8. Monthly registrations.
9. Registration chart time ranges.
10. Attendance chart grouping.
11. Closed-day treatment.
12. Group distribution percentages.
13. Unassigned children.
14. Monthly payments aggregation.
15. Monthly expenses aggregation.
16. Cash balance sourced from authoritative service.
17. Currency formatting.
18. Upcoming subscription expiration.
19. Alert classification.
20. Backup reminder conditions.
21. Recent registrations ordering.
22. Recent activity mapping.
23. Upcoming birthdays.
24. Leap-year date handling.
25. Empty dashboard.
26. Partial data-loading failures.
27. Restricted financial widgets.
28. Restricted child information.
29. Quick-action navigation.
30. Unauthorized quick actions.
31. No duplicate loading requests.
32. No uncontrolled re-render loops.
33. Dashboard refresh after data changes.
34. No fabricated fallback metrics.
35. Other modules' existing tests.

Use deterministic fixtures.

Do not use real customer data in tests.

---

# 33. UI AND VISUAL ACCEPTANCE

Visually inspect the implementation where the available development environment permits it.

Compare the dashboard against the approved concept image.

Check:

- Information hierarchy.
- Color consistency.
- Typography.
- Spacing.
- Icon quality.
- Card proportions.
- Chart readability.
- Tooltip placement.
- Button states.
- Date formatting.
- Empty states.
- Dark-theme contrast.
- Overall professional finish.

Capture screenshots at representative desktop sizes when the project tooling supports them.

Do not claim visual inspection if screenshots were not actually reviewed.

Do not alter other screens to improve dashboard consistency.

The dashboard must integrate into the existing application rather than look like a different product.

---

# 34. ACCESSIBILITY AND USABILITY

Ensure:

- Legible text.
- Sufficient contrast.
- Visible keyboard focus.
- Accessible action labels.
- Appropriate icon semantics.
- Chart data interpretation beyond color alone.
- Suitable click targets.
- No color-only warning indicators.
- Reduced-motion support where relevant.

Prioritize an efficient daily administrative workflow.

The user should immediately understand:

- How many children are registered.
- Who is present today.
- Which operations need attention.
- How attendance is evolving.
- What the enrollment trend looks like.
- Which groups are near capacity.
- What important financial information is available.
- Which action should be taken next.

---

# 35. COMPLETE QUALITY GATE

Discover and run the existing project's appropriate quality commands.

Do not assume the current repository uses the same command names as another project.

At minimum, where applicable:

- Frontend type checking.
- Frontend linting.
- Frontend automated tests.
- Frontend production build.
- Backend formatting.
- Backend static analysis.
- Backend automated tests.
- Desktop build.
- Dependency security audit.

For a Tauri/Rust/React stack, examples may include:

`npx tsc --noEmit`

`npm test`

`npm run build`

`npm audit`

`cargo fmt --check`

`cargo check --all-targets`

`cargo clippy --all-targets -- -D warnings`

`cargo test`

`npx tauri build --no-bundle`

Adapt to the actual project architecture and available scripts.

Do not suppress warnings.

Do not weaken tests.

Do not claim a build passed unless executed or backed by valid unchanged-input evidence.

If an unrelated existing failure is found, report it accurately without broadening the dashboard implementation scope.

---

# 36. SOURCE CHANGE BUDGET AND SCOPE AUDIT

At the end of implementation, inspect the complete diff.

Classify each modified file as:

A. Dashboard UI.

B. Dashboard-specific data access.

C. Dashboard-specific tests.

D. Necessary narrow integration.

E. Documentation.

Any file outside these categories must be justified.

Unexpected changes must be investigated.

Do not silently include unrelated refactoring.

Do not delete user files.

Do not use destructive Git commands.

No automatic commit is authorized.

---

# 37. PROJECT DOCUMENTATION

Update the existing four documentation files while preserving all historical context.

### CLAUDE.md

Document permanent dashboard design and data integrity rules only where needed.

### PROJECT_STATUS.md

Record actual dashboard implementation status and quality results.

### AI_PROJECT_CONTEXT.md

Update RESUME HERE with completed dashboard work, actual files changed and any remaining issues.

### DEVELOPMENT_LOG.md

APPEND ONLY.

Record:

- Verified starting state.
- Dashboard implementation scope.
- Actual components created.
- Data aggregation strategy.
- Business metric definitions.
- Security and authorization controls.
- Tests run.
- Performance observations.
- Visual acceptance results.
- Known limitations.

Do not rewrite earlier log entries.

---

# 38. GIT SAFETY

Do not automatically:

- Commit.
- Push.
- Amend.
- Reset.
- Clean.
- Stash.
- Rewrite history.
- Delete files.
- Modify unrelated work.

Leave completed dashboard changes uncommitted for owner review.

Provide a clear file-change report.

Wait for explicit authorization before creating a future dashboard checkpoint.

---

# 39. IMPLEMENTATION EXECUTION POLICY

You are explicitly authorized to implement the dashboard enhancement end-to-end.

Do not stop after planning.

Do not deliver only architecture recommendations.

Do not repeatedly ask for approval of ordinary implementation details.

Proceed through:

1. Recover actual project context.
2. Inspect dashboard architecture.
3. Map available business data.
4. Verify metric definitions.
5. Design the dashboard component structure.
6. Implement read-only data aggregation.
7. Implement premium UI components.
8. Implement charts.
9. Implement alerts and quick actions.
10. Integrate permissions.
11. Handle loading and empty states.
12. Add focused automated tests.
13. Run regression and security checks.
14. Review performance.
15. Verify visual quality.
16. Update project documentation.
17. Report the actual completed work.

If a requested feature is impossible without altering protected business behavior, implement the remaining safe dashboard functionality and report that limitation.

Never fabricate data or change unrelated modules to satisfy the mockup.

---

# 40. MANDATORY FINAL REPORT

Provide:

A. Executive Summary.

B. Verified Repository and Architecture.

C. Dashboard Files Inspected.

D. Existing Design System Reuse.

E. Approved Visual Reference Comparison.

F. Final Dashboard Sections.

G. KPI Definitions and Data Sources.

H. Registration Analytics.

I. Attendance Analytics.

J. Group Distribution and Occupancy.

K. Financial Summary and Accounting Integrity.

L. Alert System Integration.

M. Quick Action Navigation.

N. Recent Registrations.

O. Recent Activity.

P. Upcoming Birthdays.

Q. Permissions and Privacy.

R. Read-Only Data Aggregation.

S. Performance and Query Efficiency.

T. Responsive Desktop Behavior.

U. Loading and Empty States.

V. Charts and Dependency Impact.

W. UI and Accessibility Verification.

X. Frontend Tests.

Y. Backend Tests.

Z. Existing Module Regression Results.

AA. Build and Security Results.

AB. Exact Added Files.

AC. Exact Modified Files.

AD. Confirmation That Other Modules Were Preserved.

AE. Documentation Updates.

AF. Git Status.

AG. Known Limitations.

AH. Owner Acceptance Checklist.

AI. Next Authorized Action.

Only report verified results.

---

# 41. FINAL NON-NEGOTIABLE DIRECTIVE

IMPLEMENT A PREMIUM, PROFESSIONAL AND FUNCTIONAL DASHBOARD FOR GESTION CRÈCHE.

Use the approved dashboard concept image as visual inspiration.

Use the ACTUAL application architecture.

Use the ACTUAL business data.

Use the ACTUAL financial calculations.

Use the ACTUAL user permissions.

Add meaningful analytics.

Add elegant charts.

Add useful alerts.

Add professional quick actions.

Add relevant operational indicators.

Improve the dashboard information hierarchy.

Make the first screen after application launch exceptionally clear, valuable and professional.

But preserve every other application module completely.

**DASHBOARD ONLY.**

**NO APPLICATION-WIDE REDESIGN.**

**NO CHANGE TO OTHER BUSINESS MODULES.**

**NO FAKE DATA.**

**NO FINANCIAL LOGIC MODIFICATIONS.**

**NO DATABASE MIGRATIONS WITHOUT SEPARATE APPROVAL.**

**NO UNRELATED DEPENDENCY UPGRADES.**

**NO GLOBAL CSS REDESIGN.**

**NO AUTHENTICATION OR PERMISSION CHANGES.**

**NO UNAUTHORIZED DATA EXPOSURE.**

**NO AUTOMATIC GIT COMMIT.**

**NO AUTOMATIC PUSH.**

**NO DESTRUCTIVE OPERATIONS.**

**PRESERVE EVERYTHING THAT ALREADY WORKS.**

Deliver a complete, integrated, tested and premium-quality Tableau de bord.

Stop after delivering the final engineering report.

# 42. PREMIUM INTERACTION DESIGN, MICRO-ANIMATIONS AND EXECUTIVE USER EXPERIENCE

## 42.1 PRIMARY OBJECTIVE

Elevate the existing Gestion Crèche dashboard into a premium, modern, visually sophisticated and highly interactive desktop experience.

The dashboard is the first major interface the authenticated client encounters after successfully logging into the application.

It must immediately communicate professionalism, clarity, operational control and trust.

IMPORTANT:

Enhance the EXISTING dashboard.

Do not create a separate dashboard.

Do not replace the existing application shell.

Do not redesign the entire application.

Preserve all existing dashboard functionality while improving its visual quality and interactions.

## 42.2 PREMIUM BUTTON DESIGN

Every dashboard button must have a clear purpose and a professional appearance.

Use existing button components and design tokens.

Implement consistent interaction states:

- Default state.
- Hover state.
- Pressed state.
- Focus state.
- Disabled state.
- Loading state, where applicable.

Use subtle visual feedback:

- Smooth background transitions.
- Subtle elevation or shadow changes.
- Small icon transitions.
- Clear pressed feedback.
- Consistent border and radius treatment.

Create a coherent hierarchy:

- Primary actions.
- Secondary actions.
- Ghost actions.
- Icon-only actions with accessible tooltips.
- Warning or destructive actions only when genuinely required.

Quick-action buttons should be visually prominent without competing with the main KPI information.

Every button must perform its actual authorized action.

Never create decorative buttons that appear functional but do nothing.

## 42.3 MICRO-ANIMATIONS AND TRANSITIONS

Introduce refined, purposeful animations throughout the existing dashboard.

The animation philosophy must be:

Premium, smooth, restrained, fast and professional.

Recommended interactions:

1. Dashboard entrance:
   - Subtle fade-in.
   - Gentle vertical movement.
   - Controlled section appearance.
   - Avoid long entrance sequences.

2. KPI cards:
   - Soft entrance transitions.
   - Subtle hover elevation.
   - Smooth number transitions when values genuinely update.
   - No artificial continuous counting.

3. Charts:
   - Smooth initial rendering.
   - Restrained bar and line transitions.
   - Smooth tooltip appearance.
   - Subtle highlighting of selected data.

4. Buttons:
   - Smooth hover transitions.
   - Clear pressed feedback.
   - Subtle icon movement where appropriate.

5. Alerts:
   - Smooth appearance.
   - Clear severity indicators.
   - No aggressive blinking or flashing.

6. Interactive panels:
   - Smooth expansion and collapse.
   - Consistent transition timing.
   - No sudden layout jumps.

Use existing animation capabilities and dependencies whenever possible.

Do not introduce a large animation library solely for decorative effects.

Prefer lightweight CSS transitions or existing animation utilities.

Typical transition durations should remain restrained, generally around 150–250 ms for micro-interactions.

Respect reduced-motion accessibility preferences.

Never animate every component continuously.

Avoid excessive scaling, bouncing, glowing, spinning or distracting effects.

## 42.4 PREMIUM COLOR SYSTEM

Create a consistent dashboard-specific visual hierarchy using the approved visual direction.

Preferred visual identity:

- Deep navy for primary dashboard surfaces where compatible with the approved reference.
- Blue for enrollment information.
- Teal for attendance.
- Violet for group analytics.
- Cyan for capacity indicators.
- Amber for pending operations.
- Green for successful or healthy states.
- Red for genuine critical warnings.

Use colors consistently across:

- KPI cards.
- Icons.
- Chart series.
- Chart legends.
- Status indicators.
- Alert badges.
- Quick-action elements.

IMPORTANT:

Use existing application design tokens and approved palette wherever available.

If dashboard-specific tokens are necessary, scope them exclusively to the dashboard.

Do not introduce global CSS changes.

Maintain excellent contrast and readability.

Do not use color as the only indicator of meaning.

## 42.5 PROFESSIONAL ICONOGRAPHY

Use a consistent, modern icon system.

Reuse the application's existing icon library.

Every icon must have a clear semantic purpose.

Examples:

- Children: Users / Baby.
- Attendance: ClipboardCheck.
- Groups: UsersRound.
- Payments: Wallet / CreditCard.
- Cash register: Banknote.
- Occupancy: Building2.
- Registration: UserPlus.
- Alerts: AlertTriangle.
- Calendar: CalendarDays.
- Reports: ChartNoAxesCombined.
- Quick actions: Plus / ArrowRight.

Icons must:

- Have consistent visual weight.
- Follow consistent sizing.
- Align correctly with text.
- Use meaningful semantic colors.
- Avoid unnecessary decoration.
- Include accessible labels where required.

Do not mix multiple icon libraries without a justified reason.

## 42.6 ADVANCED CHART EXPERIENCE

Improve the visual and interactive quality of the existing dashboard charts.

Charts must provide:

- Smooth initial animation.
- Professional legends.
- Readable axes.
- Elegant tooltips.
- Clear data labels where useful.
- Interactive period selection.
- Highlighted active data points.
- Consistent colors.
- Proper empty states.
- Responsive resizing.

When users hover over a chart, provide meaningful information.

When users change a reporting period, update the chart using actual data.

Avoid excessive animation and unnecessary chart re-rendering.

Chart animations must not compromise performance.

The charts must remain understandable without relying exclusively on color.

## 42.7 FIRST AUTHENTICATED LANDING EXPERIENCE

The existing dashboard is the main authenticated landing experience.

Verify that the application's current navigation presents the dashboard as the first screen after successful login for the appropriate user roles.

If the existing application already behaves this way, preserve it.

If a routing adjustment is necessary, limit it to the dashboard's existing authorized landing behavior.

Do not modify authentication, login validation, session handling or permission semantics.

The initial dashboard view must immediately communicate:

- Current operational status.
- Number of registered children.
- Today's attendance.
- Important pending operations.
- Key financial indicators when authorized.
- Recent activity.
- Most useful quick actions.

Prioritize the most important information above the fold without forcing all dashboard sections into one screen.

The user should understand the operational situation within a few seconds.

## 42.8 FINAL VISUAL QUALITY REQUIREMENTS

The final dashboard must feel like a premium commercial desktop management application.

It must not look like:

- A generic admin template.
- A basic collection of cards.
- A static analytics page.
- A collection of unrelated charts.
- A visually overloaded interface.

Ensure consistency in:

- Typography.
- Spacing.
- Color hierarchy.
- Iconography.
- Shadows.
- Card proportions.
- Button hierarchy.
- Chart presentation.
- Interaction states.
- Animation timing.

The dashboard should be visually impressive while remaining practical for daily administrative work.

## 42.9 VISUAL ACCEPTANCE GATE

Before declaring completion:

1. Launch the actual desktop application where possible.
2. Navigate through the real authentication flow.
3. Verify the initial dashboard experience.
4. Test every quick-action button.
5. Test hover, focus and pressed states.
6. Test chart interactions.
7. Verify animation smoothness.
8. Check dark and light themes if both are supported.
9. Verify reduced-motion behavior.
10. Capture actual screenshots at supported desktop resolutions.
11. Compare the result with the approved design reference.
12. Verify that no other application screen has been visually modified.

Do not claim that animations, interactions or visual behavior were verified unless they were actually tested.

## 42.10 FINAL DIRECTIVE

Deliver a premium executive dashboard that combines:

- Professional visual design.
- Elegant animations.
- High-quality icons.
- Refined colors.
- Interactive charts.
- Functional quick-action buttons.
- Clear operational KPIs.
- Excellent readability.
- Fast performance.
- Real business data.
- Strict preservation of the existing application.

The result must feel like a carefully designed commercial desktop product, not a generic dashboard template.

**UPGRADE THE EXISTING DASHBOARD ONLY.**

**DO NOT CREATE A NEW DASHBOARD.**

**DO NOT REDESIGN THE APPLICATION.**

**PRESERVE ALL EXISTING MODULES AND BUSINESS LOGIC.**