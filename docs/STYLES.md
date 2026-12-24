# CSS of dictionaries and your own CSS

## What a dictionary brings

Articles in MDX, MDD and Slob are web pages with styles, pictures and scripts of their own. They are shown as they are: each dictionary in an isolated frame that sees neither the app, nor other dictionaries, nor the network.

- A `.css` file next to the dictionary wins over the one with the same name inside the MDD, as in GoldenDict.
- Addresses such as `/img/x.png` or `../x.png` and `@import` are looked up inside the dictionary. Styles from the internet are not loaded.
- `media="print"` and alternate style sheets are not applied on the screen.
- `prefers-color-scheme` follows the theme of the app, not that of the system.

DSL, LSD, StarDict and the other formats have no CSS. Their markup is turned into HTML and gets the styles of the app (`crates/core/assets/markup.css`).

## Dark theme

Most dictionaries are drawn for white paper. In the dark theme the app keeps the hues of their colours and changes the lightness until the text can be read. This includes CSS variables, inline styles and SVG. Black pictures with a transparent background stay black.

"Adapt text colours" in the settings of articles chooses where this happens: nowhere, in the dark theme, or in both.

## Your own CSS

- For all articles: Settings → Articles, separately for the light and the dark theme.
- For one dictionary: the menu of an article → About the dictionary → Look of articles. The adaptation of colours and the text size are chosen there too.

Your CSS comes after the styles of the dictionary, and that for one dictionary comes last. Conditions work in it:

```css
a { color: #304ffe }
@media (prefers-color-scheme: dark) {
  a { color: #9fc2ff }
}
```

The app sets these variables on the root of every article:

| Variable | What it colours |
|---|---|
| `--notadict-fg` | text |
| `--notadict-dim` | less important text |
| `--notadict-link` | links |
| `--notadict-accent` | notes and labels |
| `--notadict-line` | lines between articles |

Attributes of the root element tell more: `data-theme` (`light` or `dark`) and `data-format` (`mdx`, `dsl` and so on).
