// The Tauri commands and the types they exchange. Mirrors src-tauri/src/commands.rs and
// crates/brain-core/src/model.rs.
import { invoke } from "@tauri-apps/api/core";

export type IssueCode =
  | "invalidName"
  | "missingFile"
  | "unreadable"
  | "frontmatter"
  | "missingField"
  | "idMismatch"
  | "invalidList"
  | "invalidLink"
  | "brokenLink"
  | "selfLink"
  | "duplicateLink"
  | "markers"
  | "stale"
  | "layout";

export interface Issue {
  code: IssueCode;
  message: string;
}

export interface Link {
  index: number;
  to: string | null;
  label: string | null;
  issues: Issue[];
}

export interface Doc {
  name: string;
  usable: boolean;
  title: string | null;
  summary: string | null;
  issues: Issue[];
}

export interface Section {
  id: string;
  usable: boolean;
  title: string | null;
  summary: string | null;
  tech: string[];
  paths: string[];
  links: Link[];
  docs: Doc[];
  issues: Issue[];
}

export interface Position {
  x: number;
  y: number;
}

export interface Snapshot {
  brain: { exists: boolean; issues: Issue[] };
  sections: Section[];
  positions: Record<string, Position>;
  layoutIssues: Issue[];
}

export interface Project {
  name: string;
  path: string;
  snapshot: Snapshot | null;
  /** Whether BRAIN_SETUP.md is in the project. `null` if the project has a brain. */
  setup: "missing" | "current" | "different" | null;
}

export interface SavedProject {
  name: string;
  path: string;
  missing: boolean;
}

export type FileRef =
  | { kind: "brain" }
  | { kind: "section"; section: string }
  | { kind: "doc"; section: string; doc: string };

export interface FileView {
  content: string;
  body: string;
  title: string | null;
  summary: string | null;
  tech: string[];
  paths: string[];
}

export interface Fields {
  title: string;
  summary: string;
  /** Only sections have `tech` and `paths`. `null` leaves the list in the file alone. */
  tech: string[] | null;
  paths: string[] | null;
}

export interface ApiError {
  kind: string;
  message: string;
}

export function toApiError(error: unknown): ApiError {
  if (typeof error === "object" && error !== null && "kind" in error && "message" in error) {
    return error as ApiError;
  }
  return { kind: "unknown", message: String(error) };
}

export const api = {
  savedProjects: () => invoke<SavedProject[]>("saved_projects"),
  /** `null` if the project has no brain yet. */
  countSections: (path: string) => invoke<number | null>("count_sections", { path }),
  removeProject: (path: string) => invoke<void>("remove_project", { path }),
  /** Shows the folder picker. `null` if the user cancels it. */
  newProject: () => invoke<Project | null>("new_project"),
  openProject: (path: string) => invoke<Project>("open_project", { path }),
  replaceSetupFile: () => invoke<Project>("replace_setup_file"),
  reload: () => invoke<Project>("reload"),

  readFile: (file: FileRef) => invoke<FileView>("read_file", { file }),
  previewBody: (file: FileRef, text: string) => invoke<string>("preview_body", { file, text }),
  /** `base` is the text the edit started from. `null` overwrites whatever is on disk. */
  saveFile: (file: FileRef, text: string, base: string | null) =>
    invoke<Project>("save_file", { file, text, base }),
  updateFields: (file: FileRef, fields: Fields, base: string | null) =>
    invoke<Project>("update_fields", { file, fields, base }),
  repairIndex: () => invoke<Project>("repair_index"),
  repairDocs: (section: string) => invoke<Project>("repair_docs", { section }),

  createSection: (id: string, title: string, summary: string) =>
    invoke<Project>("create_section", { id, title, summary }),
  renameSection: (from: string, to: string) => invoke<Project>("rename_section", { from, to }),
  deleteSection: (id: string) => invoke<Project>("delete_section", { id }),
  createDoc: (section: string, doc: string, title: string, summary: string) =>
    invoke<Project>("create_doc", { section, doc, title, summary }),
  renameDoc: (section: string, from: string, to: string) =>
    invoke<Project>("rename_doc", { section, from, to }),
  deleteDoc: (section: string, doc: string) => invoke<Project>("delete_doc", { section, doc }),

  addLink: (from: string, to: string, label: string) =>
    invoke<Project>("add_link", { from, to, label }),
  relabelLink: (from: string, link: Link, label: string) =>
    invoke<Project>("relabel_link", { from, index: link.index, to: link.to, label }),
  removeLink: (from: string, link: Link) =>
    invoke<Project>("remove_link", { from, index: link.index, to: link.to }),
  savePositions: (positions: Record<string, Position>) =>
    invoke<Project>("save_positions", { positions }),
};
