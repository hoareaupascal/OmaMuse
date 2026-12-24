# OmaMuse — Agent Instructions

## 1. Project Identity

OmaMuse is an Omarchy-exclusive desktop application for collecting, organizing and managing visual inspiration.

It is a local-first, Pinterest-inspired visual library designed specifically for the Omarchy Linux ecosystem.

The application uses:

- Tauri
- React
- TypeScript
- Vite
- Rust
- SQLite
- Local filesystem storage

OmaMuse is not intended to be a generic cross-platform desktop application.

Its primary objective is to feel like a native member of the Omarchy desktop ecosystem.

## 2. Mandatory Documentation

Before performing any implementation work, read the relevant project documentation.

The project documentation is the source of truth.

Required documents:

- `docs/PRODUCT_SPEC.md`
- `docs/DESIGN_SYSTEM.md`
- `docs/TECHNICAL_ARCHITECTURE.md`
- `docs/DATA_MODEL.md`
- `docs/ROADMAP.md`

Also inspect:

- `references/1-main`
- `references/2-openedImage`

When working on a specific feature, consult all relevant documentation before making implementation decisions.

If documentation conflicts, do not silently choose an interpretation. Identify the conflict and propose a resolution.

Do not invent requirements that contradict the documented scope.

## 3. Mandatory Omaflix Inspection

Before implementing application architecture, styling, theming or reusable infrastructure, inspect the existing Omaflix codebase.

Omaflix is an existing project whose technology stack and Omarchy theme implementation should serve as the primary reference.

Inspect:

- Tauri configuration.
- React architecture.
- TypeScript configuration.
- Vite configuration.
- Tailwind configuration, if present.
- Theme implementation.
- Theme-switching mechanism.
- CSS variables.
- Typography configuration.
- Existing UI components.
- Icon conventions.
- Native Rust integrations.
- Existing reusable utilities.

### Theme Reuse — Critical Requirement

The Omarchy theme implementation must be reused from Omaflix wherever technically appropriate.

Do not independently recreate the theme system.

Do not introduce a competing theme architecture.

Do not hardcode a separate color palette.

The active Omarchy theme must be respected throughout OmaMuse.

If the Omaflix implementation cannot be reused directly because of architectural differences, explain why and propose the smallest compatible adaptation.

Do not modify Omaflix itself without explicit authorization.

## 4. Omarchy Exclusivity

OmaMuse targets Omarchy Linux exclusively.

Prioritize:

- Omarchy conventions.
- Existing Omarchy configuration.
- Native Linux filesystem conventions.
- Omarchy theme integration.
- Omarchy typography.
- Native desktop behavior.

Do not introduce cross-platform compatibility layers unless they are required by Tauri itself.

Do not spend development effort on Windows or macOS support.

### Typography

Font priority:

1. Current configured Omarchy system font.
2. JetBrains Mono fallback.

JetBrains Mono is already installed on Omarchy systems.

Avoid bundling additional fonts without a strong technical reason.

## 5. Agent Responsibilities

### Primary Development Agent: omarchy-dev

The `omarchy-dev` agent is responsible for:

- Omarchy-specific development.
- Native-looking application interfaces.
- Omarchy design conventions.
- Theme integration.
- UI consistency.
- Omarchy plugin development when required.

The agent must understand both the application's functional requirements and Omarchy's visual conventions.

### General Engineering Responsibilities

All agents working on OmaMuse must:

- Follow the same project documentation.
- Respect the existing architecture.
- Avoid conflicting implementations.
- Communicate architectural changes.
- Update relevant documentation.
- Test their modifications.

Do not assume that specialized agents have permission to change the architecture independently.

## 6. Development Workflow

### Before Starting a Task

1. Understand the requested task.
2. Read the relevant documentation.
3. Inspect the existing implementation.
4. Identify affected components and dependencies.
5. Check whether existing utilities or components can be reused.
6. Establish a clear implementation plan.

Do not start generating code immediately without understanding the task.

### During Implementation

- Work incrementally.
- Keep changes focused.
- Respect existing conventions.
- Prefer reusable components.
- Maintain TypeScript type safety.
- Keep Rust responsibilities separate from frontend responsibilities.
- Avoid unnecessary dependencies.
- Avoid unnecessary abstractions.
- Preserve existing functionality.
- Handle errors explicitly.

Do not rewrite working infrastructure merely because another implementation is preferred.

### After Implementation

1. Review the modified files.
2. Run relevant tests.
3. Run TypeScript checks.
4. Run Rust checks where applicable.
5. Verify the application builds.
6. Test the affected functionality.
7. Check for regressions.
8. Update documentation if necessary.

Never claim that functionality works without appropriate verification.

## 7. Architecture Rules

Follow `docs/TECHNICAL_ARCHITECTURE.md`.

### Frontend

React and TypeScript are responsible for:

- Presentation.
- Application navigation.
- Gallery rendering.
- Image viewer.
- User interactions.
- Application state.

Keep components focused and reusable.

Avoid unnecessarily large components.

### Backend

Rust is responsible for:

- Filesystem operations.
- Image processing.
- Thumbnail generation.
- Metadata extraction.
- Color extraction.
- SQLite access.
- Native desktop operations.

Use clearly defined Tauri commands to communicate with the frontend.

### Database

SQLite is the structured data store.

Requirements:

- Use versioned migrations.
- Enforce foreign keys.
- Use transactions where necessary.
- Preserve data across application updates.
- Follow the documented data model.

Do not store original image binaries inside SQLite.

### Filesystem

Original images belong in the application-managed local library.

Use stable UUIDs and relative storage references.

Never assume an image is permanently associated with a hardcoded absolute path.

## 8. Local-First Requirement

V1 must work entirely locally.

Do not introduce:

- Remote backend servers.
- User authentication.
- Cloud accounts.
- External image hosting.
- Remote databases.
- External API dependencies.
- Cloud synchronization.

Image importing, metadata extraction, thumbnail generation and color palette extraction must happen locally.

Future cloud functionality is an architectural consideration only.

Do not implement it prematurely.

## 9. Storage and Image Safety

Image operations must be handled carefully.

- Validate imported files.
- Preserve original images.
- Never overwrite originals during processing.
- Avoid unsafe filesystem operations.
- Prevent path traversal.
- Handle corrupted images.
- Handle interrupted imports.
- Avoid orphaned files where possible.
- Avoid inconsistent database records.
- Confirm destructive operations.

Deleting collections, folders or tags must never silently delete original image files.

## 10. Design and UI Requirements

Follow `docs/DESIGN_SYSTEM.md`.

The interface must:

- Respect the active Omarchy theme.
- Use the configured system font or JetBrains Mono fallback.
- Maintain the specified left navigation rail.
- Maintain the explorer sidebar.
- Use a genuine Pinterest-style masonry gallery.
- Preserve original image aspect ratios.
- Use an integrated image detail viewer.
- Maintain the right-side metadata inspector.
- Include the representative color palette.
- Remain minimal and image-focused.

Do not introduce an unrelated visual design language.

Do not use excessive gradients, shadows, animations or decorative elements.

Avoid generic dashboard aesthetics.

The interface must feel like an Omarchy application.

## 11. Reference Screenshots

Two visual references exist in `references/`.

### 1-main

Reference for:

- Main application layout.
- Navigation rail.
- Explorer sidebar.
- Masonry gallery.
- Toolbar.
- Collections and filters.

### 2-openedImage

Reference for:

- Image detail viewer.
- Large image preview.
- Right-side inspector.
- Image metadata.
- Tags.
- Color palette.
- Viewer actions.

Inspect the actual images before implementing their corresponding interfaces.

Do not rely exclusively on textual descriptions.

## 12. Scope Control

Follow `docs/ROADMAP.md`.

Implement phases incrementally.

Do not start several major phases simultaneously.

Do not implement future features unless explicitly requested.

Avoid scope creep.

If a task introduces a significant architectural change, explain the implications before proceeding.

### Explicitly Excluded From V1

- Cloud synchronization.
- VPS integration.
- User accounts.
- Remote storage.
- AI-powered image classification.
- External APIs.
- Cross-platform compatibility.

## 13. Dependency Management

Prefer existing project dependencies.

Before adding a new dependency:

1. Determine whether an existing library already provides the functionality.
2. Evaluate maintenance and compatibility.
3. Consider application size and performance.
4. Avoid unnecessary overlapping libraries.
5. Explain significant dependency additions.

Do not introduce large frameworks for small isolated features.

## 14. Documentation Maintenance

Documentation must remain consistent with the implementation.

Update relevant Markdown files when:

- Architecture changes.
- Database schema changes.
- Dependencies change.
- Features are added or removed.
- Roadmap milestones change.
- Important implementation decisions are made.

Do not silently change documented requirements.

## 15. Git and Change Management

Keep changes focused and reviewable.

- Do not overwrite unrelated work.
- Do not delete existing files without justification.
- Do not modify Omaflix without explicit authorization.
- Avoid unnecessary generated files in Git.
- Keep secrets and credentials out of the repository.
- Prefer descriptive commits when committing is requested.

Do not automatically commit or push changes unless explicitly authorized.

## 16. Communication Requirements

At the beginning of substantial tasks, briefly explain:

- What will be implemented.
- Which existing components or infrastructure will be reused.
- Which files will be affected.
- Any important technical considerations.

At the end of tasks, report:

- What was implemented.
- Files created or modified.
- Tests performed.
- Build results.
- Known limitations.
- Remaining work.

Be transparent about untested functionality.

Do not claim completion when acceptance criteria remain unmet.

## 17. Final Principles

These principles take precedence throughout OmaMuse development:

1. Omarchy exclusivity.
2. Reuse Omaflix's existing theme implementation.
3. Follow the documented product scope.
4. Preserve the local-first architecture.
5. Maintain a clean separation of responsibilities.
6. Preserve user data and original images.
7. Avoid unnecessary dependencies and overengineering.
8. Implement incrementally.
9. Verify functionality before claiming completion.
10. Keep documentation synchronized with the implementation.

**Build OmaMuse as a lightweight, polished and genuinely native-feeling Omarchy application.**
