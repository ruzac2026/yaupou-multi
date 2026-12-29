import type { ManagerSnapshot } from "../types";

export interface DesktopExtensionHost {
  rerender(): void;
  syncOverlay(): void;
}

export interface ExtensionUnreadTargetAccount {
  kind: "account";
  providerId: string;
  uuid: string;
}

export interface ExtensionUnreadTargetGroup {
  kind: "group";
  groupId: string;
}

export type ExtensionUnreadTarget = ExtensionUnreadTargetAccount | ExtensionUnreadTargetGroup;

export interface DesktopExtensionContext {
  snapshot: ManagerSnapshot;
  activeTab: string;
  searchQuery: string;
  splitLeftVisible?: boolean;
  splitRightVisible?: boolean;
  hasOverlayModal?: boolean;
  ensureSplitRightVisible?(): void;
  setActiveTab(tab: string): void;
  rerender(): void;
  syncOverlay(): void;
  closeHostModal(): Promise<void>;
  clearUnread?(target: ExtensionUnreadTarget): boolean;
  getUnreadCount?(target: ExtensionUnreadTarget): number;
  t(text: string, ...args: Array<string | number>): string;
  tHtml(text: string, ...args: Array<string | number>): string;
  escapeHtml(value: string): string;
  modalOverlayClass(): string;
  showToast(message: string): void;
}

export interface DesktopExtensionRailItem {
  html: string;
  hasAlert?: boolean;
}

export interface DesktopExtensionTab {
  id: string;
  label(ctx: DesktopExtensionContext): string;
  railLabel?(ctx: DesktopExtensionContext): string;
  railIconSvg?: string;
  railAriaLabel?(ctx: DesktopExtensionContext): string;
  renderRailItems?(ctx: DesktopExtensionContext): DesktopExtensionRailItem[];
  searchPlaceholder(ctx: DesktopExtensionContext): string;
  plusTitle(ctx: DesktopExtensionContext): string;
  hidesNativeWebview?: boolean;
  fullWidthStage?: boolean;
  onSelect?(ctx: DesktopExtensionContext): void;
  onDeselect?(ctx: DesktopExtensionContext): void;
  renderList(ctx: DesktopExtensionContext): string;
  renderStage(ctx: DesktopExtensionContext): string;
  renderSplitStage?(ctx: DesktopExtensionContext): string;
  onSplitActivate?(ctx: DesktopExtensionContext): void;
  onPlusClick(ctx: DesktopExtensionContext): void;
}

export interface DesktopExtensionCommandItem {
  label: string;
  tag: string;
  action: string;
  payload?: string;
}

export interface DesktopExtension {
  id: string;
  preservedInputIds?: string[];
  desktopTabs?: DesktopExtensionTab[];
  init?(host: DesktopExtensionHost): void;
  isModalOpen?(): boolean;
  closeModal?(): boolean;
  renderModal?(ctx: DesktopExtensionContext): string;
  renderSettingsSection?(ctx: DesktopExtensionContext): string;
  bindEvents?(ctx: DesktopExtensionContext): void;
  patchOnSnapshot?(prev: ManagerSnapshot, ctx: DesktopExtensionContext): boolean;
  isSourceFocused?(target: ExtensionUnreadTarget): boolean;
  refreshUnreadIndicators?(ctx: DesktopExtensionContext): void;
  commandPaletteItems?(
    ctx: DesktopExtensionContext,
    query: string
  ): DesktopExtensionCommandItem[];
  handleCommandAction?(
    action: string,
    payload: string,
    ctx: DesktopExtensionContext
  ): boolean | Promise<boolean>;
}

// 本地 fork 删改：本地/Pro 扩展加载已移除，仅保留 interface 与空 stub。
export function getDesktopExtensions(): readonly DesktopExtension[] {
  return [];
}

export function hasProExtensions(): boolean {
  return false;
}

export function getDesktopExtensionTabs(): DesktopExtensionTab[] {
  return [];
}

export function findDesktopExtensionTab(id: string): DesktopExtensionTab | undefined {
  void id;
  return undefined;
}

export function hasActiveExtensionModal(): boolean {
  return false;
}

export function closeActiveExtensionModal(): boolean {
  return false;
}

export function collectExtensionPreservedInputIds(): string[] {
  return [];
}
