# lib-design

Mattilsynets [designsystem](https://github.com/Mattilsynet/design) for
server-rendret HTML: CSS-en som en `<style>`-tag og typede navn på
CSS-klassene.

Designsystemet bruker CSS-moduler, så klassenavnene får en hash, for eksempel
`_button_19r25_239`. Hashen endres mellom versjoner. `STYLES` gir riktig navn
for den versjonen som ligger i liben.

## Bruk

```toml
lib-design = { git = "ssh://git@github.com/Mattilsynet/landdyrtilsyn-libs" }
```

```rust
let html = format!(
    "<head>{}</head><body><button class=\"{}\">Lagre</button></body>",
    lib_design::STYLE_TAG,
    lib_design::STYLES.button,
);
```

- `STYLES.<navn>` gir klassen eller klassene for en komponent. Noen verdier
  inneholder to klasser, for eksempel `"_button_19r25_239 _ds-button_5q320_1"`.
  Bruk hele strengen i `class`.
- `STYLE_TAG` er hele CSS-en pakket inn i `<style>…</style>`.
- `CSS` er den samme CSS-en uten tag.

Alt settes inn når liben kompileres, så ingenting lastes eller allokeres når
programmet kjører. CSS-en er rundt 450 kB og har ingen eksterne referanser.
Den kommer med i hver side som bruker `STYLE_TAG`.

Liben inneholder bare CSS. JavaScript fra designsystemet er ikke med.

## Hvordan klassene lages

`build.rs` leser `assets/styles.json` og lager `Styles`-strukturen og
`STYLES`-konstanten når liben kompileres. Ingen klassenavn er skrevet inn for
hånd. Hvis en klasse fjernes eller får nytt navn i designsystemet, kompilerer
ikke kode som fortsatt bruker den.

For å se strukturen som er laget, kan du hoppe til definisjonen av `Styles` i
editoren eller åpne `target/debug/build/lib-design-*/out/styles.rs`.

## Oppdatere designsystemet

Foreløpig ligger en kopi av designsystemet i `assets/`. Automatisk henting
kommer senere.

1. Bygg designsystemet i en lokal checkout av
   [Mattilsynet/design](https://github.com/Mattilsynet/design):

   ```bash
   npm ci && npm run build
   ```

2. Kopier `mtds/styles.css` og `mtds/styles.json` til `assets/`:

   ```bash
   lib-design/update-assets.sh             # forventer ../design ved siden av repoet
   lib-design/update-assets.sh <sti>       # eller en annen checkout
   ```

3. Kompiler. Hvis klasser er fjernet eller har fått nytt navn, feiler
   kompileringen i kode som bruker dem.
