// Auto-generated Volume I Inverted Dark Charcoal (#0D1117) Front Cover w/ 0.125" Bleed
// Canvas: 133.35 mm x 209.55 mm (5.25 in x 8.25 in = 1575 x 2475 px @ 300 DPI)

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")
#let bg_charcoal = rgb("#0D1117")
#let fg_crisp    = rgb("#F0F6FC")
#let fg_muted    = rgb("#9CA8B8")
#let rule_subtle = rgb("#3B4654")

#set page(
  width: 133.35mm,
  height: 209.55mm,
  margin: 12.7mm, // 3.175mm bleed + 9.525mm (>0.25in) safe zone on all 4 edges
  fill: bg_charcoal,
)

#set text(
  font: body_font,
  fill: fg_crisp,
  lang: "en",
)

// Exact matching double-frame geometry pairing with Volume II's white cover
#box(
  width: 100%,
  height: 100%,
  stroke: 1.4pt + fg_crisp,
  inset: 1.6mm,
)[
  #box(
    width: 100%,
    height: 100%,
    stroke: 0.45pt + rule_subtle,
    inset: (x: 6.5mm, y: 7.5mm),
  )[
    #align(center)[
      #text(size: 7.4pt, weight: "bold", tracking: 1.3pt, fill: fg_muted)[KLASTOS COMPUTING SERIES  •  VOLUME I]
      #v(3.5mm)
      #line(length: 36mm, stroke: 0.7pt + rule_subtle)
      #v(6mm)

      #set par(justify: false, leading: 0.34em)
      #text(size: 27pt, weight: "bold", tracking: 0.8pt, fill: fg_crisp)[KlastOS]

      #v(4.2mm)
      #set par(leading: 0.46em)
      #text(size: 10.5pt, style: "italic", fill: rgb("#C9D1D9"))[
        System Architecture, Installation
& User Manual
      ]

      #v(1fr)
      #image("../assets/klastos_logo_300dpi_darkcover.png", width: 64mm)
      #v(1fr)

      #line(length: 62mm, stroke: 0.45pt + rule_subtle)
      #v(3.5mm)
      #box(
        fill: fg_crisp,
        radius: 2.5pt,
        inset: (x: 4.5mm, y: 2.1mm),
      )[
        #text(size: 7.9pt, weight: "bold", tracking: 0.5pt, fill: bg_charcoal)[KlastOS Technical Reference • v0.1.0 'Mochi']
      ]
      #v(2.2mm)
      #text(size: 7pt, fill: fg_muted)[CC BY-SA 4.0  •  GNU GPLv3  •  ARMv6 / AArch64 / RISC-V]
    ]
  ]
]
