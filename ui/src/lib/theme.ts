import {
  argbFromHex,
  Hct,
  hexFromArgb,
  MaterialDynamicColors,
  SchemeExpressive,
  SchemeMonochrome,
  SchemeNeutral,
  SchemeTonalSpot,
  SchemeVibrant,
  type DynamicScheme,
} from '@material/material-color-utilities';

export interface AccentPreset {
  id: string;
  labelKey:
    | 'accentIndigo'
    | 'accentBlue'
    | 'accentTeal'
    | 'accentGreen'
    | 'accentAmber'
    | 'accentRose'
    | 'accentPurple'
    | 'accentSlate';
  hex: string;
}

export const ACCENT_PRESETS: readonly AccentPreset[] = [
  { id: 'indigo', labelKey: 'accentIndigo', hex: '#4F5BD5' },
  { id: 'blue', labelKey: 'accentBlue', hex: '#1A73E8' },
  { id: 'teal', labelKey: 'accentTeal', hex: '#00897B' },
  { id: 'green', labelKey: 'accentGreen', hex: '#2E7D32' },
  { id: 'amber', labelKey: 'accentAmber', hex: '#EF6C00' },
  { id: 'rose', labelKey: 'accentRose', hex: '#D81B60' },
  { id: 'purple', labelKey: 'accentPurple', hex: '#7C4DFF' },
  { id: 'slate', labelKey: 'accentSlate', hex: '#546E7A' },
];

export const PALETTE_STYLES = [
  { id: 0, labelKey: 'paletteTonalSpot' },
  { id: 1, labelKey: 'paletteExpressive' },
  { id: 2, labelKey: 'paletteVibrant' },
  { id: 3, labelKey: 'paletteNeutral' },
  { id: 4, labelKey: 'paletteMonochrome' },
] as const;

export interface M3ColorScheme {
  primary: string;
  onPrimary: string;
  primaryContainer: string;
  onPrimaryContainer: string;
  secondary: string;
  onSecondary: string;
  secondaryContainer: string;
  onSecondaryContainer: string;
  tertiary: string;
  onTertiary: string;
  tertiaryContainer: string;
  onTertiaryContainer: string;
  background: string;
  onBackground: string;
  surface: string;
  onSurface: string;
  surfaceVariant: string;
  onSurfaceVariant: string;
  surfaceDim: string;
  surfaceBright: string;
  surfaceContainerLowest: string;
  surfaceContainerLow: string;
  surfaceContainer: string;
  surfaceContainerHigh: string;
  surfaceContainerHighest: string;
  outline: string;
  outlineVariant: string;
  inverseSurface: string;
  inverseOnSurface: string;
  inversePrimary: string;
  error: string;
  onError: string;
  errorContainer: string;
  onErrorContainer: string;
}

export interface SystemDynamicColors {
  supported: boolean;
  seed?: string;
  light?: Partial<M3ColorScheme>;
  dark?: Partial<M3ColorScheme>;
}

export interface SystemFontInfo {
  available: boolean;
  variable?: boolean;
  cyrFallback?: boolean;
}

export interface ThemeConfig {
  dark: boolean;
  useDynamicColor: boolean;
  accentColor: string;
  paletteStyle: number;
  amoledBlack: boolean;
  highContrast: boolean;
}

export function parseHexColor(raw: string): string | null {
  const cleaned = raw.trim().replace(/^#/, '');
  if (!/^[0-9a-fA-F]{6}$/.test(cleaned)) return null;
  return `#${cleaned.toUpperCase()}`;
}

export function resolveAccentHex(accentKey: string): string {
  const preset = ACCENT_PRESETS.find((p) => p.id.toLowerCase() === accentKey.toLowerCase());
  if (preset) return preset.hex;
  return parseHexColor(accentKey) ?? ACCENT_PRESETS[0].hex;
}

export function isLightHex(hex: string): boolean {
  const clean = parseHexColor(hex);
  if (!clean) return false;
  const r = parseInt(clean.slice(1, 3), 16) / 255;
  const g = parseInt(clean.slice(3, 5), 16) / 255;
  const b = parseInt(clean.slice(5, 7), 16) / 255;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.45;
}

const mdc = new MaterialDynamicColors();

function dynamicSchemeFromSeed(
  seedHex: string,
  isDark: boolean,
  paletteStyle: number,
  highContrast: boolean,
): M3ColorScheme {
  const hct = Hct.fromInt(argbFromHex(seedHex));
  const contrast = highContrast ? 1.0 : 0.0;
  let scheme: DynamicScheme;
  switch (paletteStyle) {
    case 1:
      scheme = new SchemeExpressive(hct, isDark, contrast, '2025');
      break;
    case 2:
      scheme = new SchemeVibrant(hct, isDark, contrast, '2025');
      break;
    case 3:
      scheme = new SchemeNeutral(hct, isDark, contrast, '2025');
      break;
    case 4:
      scheme = new SchemeMonochrome(hct, isDark, contrast, '2025');
      break;
    default:
      scheme = new SchemeTonalSpot(hct, isDark, contrast, '2025');
      break;
  }

  const pick = (token: { getArgb: (s: DynamicScheme) => number }) => hexFromArgb(token.getArgb(scheme));
  return {
    primary: pick(mdc.primary()),
    onPrimary: pick(mdc.onPrimary()),
    primaryContainer: pick(mdc.primaryContainer()),
    onPrimaryContainer: pick(mdc.onPrimaryContainer()),
    secondary: pick(mdc.secondary()),
    onSecondary: pick(mdc.onSecondary()),
    secondaryContainer: pick(mdc.secondaryContainer()),
    onSecondaryContainer: pick(mdc.onSecondaryContainer()),
    tertiary: pick(mdc.tertiary()),
    onTertiary: pick(mdc.onTertiary()),
    tertiaryContainer: pick(mdc.tertiaryContainer()),
    onTertiaryContainer: pick(mdc.onTertiaryContainer()),
    background: pick(mdc.background()),
    onBackground: pick(mdc.onBackground()),
    surface: pick(mdc.surface()),
    onSurface: pick(mdc.onSurface()),
    surfaceVariant: pick(mdc.surfaceVariant()),
    onSurfaceVariant: pick(mdc.onSurfaceVariant()),
    surfaceDim: pick(mdc.surfaceDim()),
    surfaceBright: pick(mdc.surfaceBright()),
    surfaceContainerLowest: pick(mdc.surfaceContainerLowest()),
    surfaceContainerLow: pick(mdc.surfaceContainerLow()),
    surfaceContainer: pick(mdc.surfaceContainer()),
    surfaceContainerHigh: pick(mdc.surfaceContainerHigh()),
    surfaceContainerHighest: pick(mdc.surfaceContainerHighest()),
    outline: pick(mdc.outline()),
    outlineVariant: pick(mdc.outlineVariant()),
    inverseSurface: pick(mdc.inverseSurface()),
    inverseOnSurface: pick(mdc.inverseOnSurface()),
    inversePrimary: pick(mdc.inversePrimary()),
    error: pick(mdc.error()),
    onError: pick(mdc.onError()),
    errorContainer: pick(mdc.errorContainer()),
    onErrorContainer: pick(mdc.onErrorContainer()),
  };
}

function withAmoledBlack(scheme: M3ColorScheme): M3ColorScheme {
  return {
    ...scheme,
    background: '#000000',
    surface: '#000000',
    surfaceDim: '#000000',
    surfaceContainerLowest: '#000000',
    surfaceContainerLow: '#0A0A0C',
    surfaceContainer: '#121215',
    surfaceContainerHigh: '#1A1A1E',
    surfaceContainerHighest: '#222227',
  };
}

export function buildColorScheme(config: ThemeConfig, system?: SystemDynamicColors): M3ColorScheme {
  let base: M3ColorScheme;
  if (config.useDynamicColor && system?.supported && system.seed) {
    const seed = parseHexColor(system.seed) ?? resolveAccentHex(config.accentColor);
    const nativeOverlay = !config.highContrast ? (config.dark ? system.dark : system.light) : undefined;
    base = dynamicSchemeFromSeed(seed, config.dark, 0, config.highContrast);
    if (nativeOverlay) {
      base = { ...base, ...nativeOverlay };
    }
  } else {
    base = dynamicSchemeFromSeed(
      resolveAccentHex(config.accentColor),
      config.dark,
      config.paletteStyle,
      config.highContrast,
    );
  }
  return config.dark && config.amoledBlack ? withAmoledBlack(base) : base;
}

const CSS_VARS = [
  '--m3-primary',
  '--m3-on-primary',
  '--m3-primary-container',
  '--m3-on-primary-container',
  '--m3-secondary',
  '--m3-on-secondary',
  '--m3-secondary-container',
  '--m3-on-secondary-container',
  '--m3-tertiary',
  '--m3-on-tertiary',
  '--m3-tertiary-container',
  '--m3-on-tertiary-container',
  '--m3-bg',
  '--m3-on-bg',
  '--m3-surface',
  '--m3-on-surface',
  '--m3-surface-variant',
  '--m3-on-surface-variant',
  '--m3-surface-dim',
  '--m3-surface-bright',
  '--m3-surface-lowest',
  '--m3-surface-low',
  '--m3-surface-container',
  '--m3-surface-high',
  '--m3-surface-highest',
  '--m3-outline',
  '--m3-outline-variant',
  '--m3-inverse-surface',
  '--m3-inverse-on-surface',
  '--m3-inverse-primary',
  '--m3-error',
  '--m3-on-error',
  '--m3-error-container',
  '--m3-on-error-container',
  '--bg',
  '--card',
  '--soft',
  '--line',
  '--fg',
  '--dim',
  '--accent',
  '--on-accent',
  '--off',
  '--bad',
  '--shadow',
] as const;

export function applySchemeToRoot(
  root: HTMLElement,
  scheme: M3ColorScheme,
  dark: boolean,
  reader: boolean,
): string {
  root.dataset.theme = dark ? 'dark' : 'light';
  root.classList.toggle('reader', reader);

  if (reader) {
    for (const v of CSS_VARS) root.style.removeProperty(v);
    return getComputedStyle(root).getPropertyValue('--bg').trim() || (dark ? '#141615' : '#ffffff');
  }

  const map: Record<(typeof CSS_VARS)[number], string> = {
    '--m3-primary': scheme.primary,
    '--m3-on-primary': scheme.onPrimary,
    '--m3-primary-container': scheme.primaryContainer,
    '--m3-on-primary-container': scheme.onPrimaryContainer,
    '--m3-secondary': scheme.secondary,
    '--m3-on-secondary': scheme.onSecondary,
    '--m3-secondary-container': scheme.secondaryContainer,
    '--m3-on-secondary-container': scheme.onSecondaryContainer,
    '--m3-tertiary': scheme.tertiary,
    '--m3-on-tertiary': scheme.onTertiary,
    '--m3-tertiary-container': scheme.tertiaryContainer,
    '--m3-on-tertiary-container': scheme.onTertiaryContainer,
    '--m3-bg': scheme.background,
    '--m3-on-bg': scheme.onBackground,
    '--m3-surface': scheme.surface,
    '--m3-on-surface': scheme.onSurface,
    '--m3-surface-variant': scheme.surfaceVariant,
    '--m3-on-surface-variant': scheme.onSurfaceVariant,
    '--m3-surface-dim': scheme.surfaceDim,
    '--m3-surface-bright': scheme.surfaceBright,
    '--m3-surface-lowest': scheme.surfaceContainerLowest,
    '--m3-surface-low': scheme.surfaceContainerLow,
    '--m3-surface-container': scheme.surfaceContainer,
    '--m3-surface-high': scheme.surfaceContainerHigh,
    '--m3-surface-highest': scheme.surfaceContainerHighest,
    '--m3-outline': scheme.outline,
    '--m3-outline-variant': scheme.outlineVariant,
    '--m3-inverse-surface': scheme.inverseSurface,
    '--m3-inverse-on-surface': scheme.inverseOnSurface,
    '--m3-inverse-primary': scheme.inversePrimary,
    '--m3-error': scheme.error,
    '--m3-on-error': scheme.onError,
    '--m3-error-container': scheme.errorContainer,
    '--m3-on-error-container': scheme.onErrorContainer,
    // Legacy Notadict token mappings for seamless compatibility across all screens.
    '--bg': scheme.background,
    '--card': scheme.surfaceContainer,
    '--soft': scheme.surfaceContainerHighest,
    '--line': scheme.outlineVariant,
    '--fg': scheme.onSurface,
    '--dim': scheme.onSurfaceVariant,
    '--accent': scheme.primary,
    '--on-accent': scheme.onPrimary,
    '--off': scheme.outline,
    '--bad': scheme.error,
    '--shadow': dark ? 'none' : '0 1px 2px rgba(0,0,0,0.06), 0 2px 6px rgba(0,0,0,0.04)',
  };

  for (const [k, v] of Object.entries(map)) {
    root.style.setProperty(k, v);
  }
  return scheme.background;
}

export function buildSystemFontCss(info: SystemFontInfo | undefined, baseUrl: string | undefined): string {
  if (!info?.available || !baseUrl) return '';
  const faces: string[] = [];
  if (info.variable) {
    faces.push(
      `@font-face{font-family:'SystemAppFont';src:url('${baseUrl}sysfont/400');font-weight:100 900;font-style:normal;font-display:swap;}`,
    );
  } else {
    for (const w of [400, 500, 600, 700]) {
      faces.push(
        `@font-face{font-family:'SystemAppFont';src:url('${baseUrl}sysfont/${w}');font-weight:${w};font-style:normal;font-display:swap;}`,
      );
    }
  }
  if (info.cyrFallback) {
    faces.push(
      `@font-face{font-family:'SystemAppFontCyr';src:url('${baseUrl}sysfont/cyr400');font-weight:400;font-style:normal;font-display:swap;}`,
      `@font-face{font-family:'SystemAppFontCyr';src:url('${baseUrl}sysfont/cyr700');font-weight:700;font-style:normal;font-display:swap;}`,
    );
  }
  const stack = `'SystemAppFont',${info.cyrFallback ? "'SystemAppFontCyr'," : ''}system-ui,-apple-system,Roboto,'Noto Sans',sans-serif`;
  return `${faces.join('')}:root{--app-font:${stack};}`;
}

export function applySystemFont(info: SystemFontInfo | undefined, baseUrl: string | undefined): void {
  const id = 'notadict-sys-font';
  let el = document.getElementById(id) as HTMLStyleElement | null;
  const css = buildSystemFontCss(info, baseUrl);
  if (!css) {
    el?.remove();
    return;
  }
  if (!el) {
    el = document.createElement('style');
    el.id = id;
    document.head.appendChild(el);
  }
  if (el.textContent !== css) el.textContent = css;
}

export function articleThemeCss(
  scheme: M3ColorScheme,
  dark: boolean,
  reader: boolean,
  fontCss = '',
): string {
  const fontRule = fontCss ? `${fontCss}body{font-family:var(--app-font);}` : '';
  if (reader) {
    return `${fontRule}:root{--notadict-fg:${dark ? '#fff' : '#000'}!important;--notadict-dim:${dark ? '#ccc' : '#333'}!important}*{transition:none!important;animation:none!important}`;
  }
  return `${fontRule}:root{color-scheme:${dark ? 'dark' : 'light'}!important;--notadict-fg:${scheme.onSurface}!important;--notadict-dim:${scheme.onSurfaceVariant}!important;--notadict-link:${scheme.primary}!important;--notadict-accent:${scheme.tertiary}!important;--notadict-line:${scheme.outlineVariant}!important;--notadict-bg:${scheme.surfaceContainer}!important}html,body{background:${scheme.surfaceContainer}!important;color-scheme:${dark ? 'dark' : 'light'}!important}.notadict-tip{background:${scheme.inverseSurface}!important;color:${scheme.inverseOnSurface}!important}`;
}
