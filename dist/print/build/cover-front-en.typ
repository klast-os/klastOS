// Auto-generated Blurb 5x8 in Warm Light Front Cover with 0.125 in (3.175 mm) Full Bleed
// Canvas: 133.35 mm x 209.55 mm (5.25 in x 8.25 in = 1575 x 2475 px @ 300 DPI)

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")

#let bg_cream     = rgb("#FBF5E8")
#let grid_line    = rgb("#EFE5D0")
#let ink_charcoal = rgb("#231C18")
#let ink_cocoa    = rgb("#5A483C")
#let warm_amber   = rgb("#E5A446")
#let soft_amber   = rgb("#FCE5B8")
#let coral_terra  = rgb("#D8654F")
#let calm_teal    = rgb("#2F7D80")
#let soft_teal    = rgb("#DCEFEF")
#let card_cream   = rgb("#FFFDF8")

#set page(
  width: 133.35mm,
  height: 209.55mm,
  margin: 12.7mm, // 3.175mm bleed + 9.525mm (>0.25in) safe zone on all 4 edges!
  fill: bg_cream,
  background: {
    // Subtle full-bleed notebook coordinate grid matching Mochi's interior illustrations!
    for gx in range(1, 22) {
      place(top + left, dx: gx * 6.35mm, line(angle: 90deg, length: 209.55mm, stroke: 0.32pt + grid_line))
    }
    for gy in range(1, 33) {
      place(top + left, dy: gy * 6.35mm, line(length: 133.35mm, stroke: 0.32pt + grid_line))
    }
    // Warm top & bottom full-bleed ribbon accents
    place(top + left, rect(width: 100%, height: 4.4mm, fill: warm_amber))
    place(bottom + left, rect(width: 100%, height: 4.4mm, fill: calm_teal))
  },
)

#set text(
  font: body_font,
  fill: ink_charcoal,
  lang: "en",
  hyphenate: false,
)

// Double-framed warm notebook card safely inside the Blurb trim area
#box(
  width: 100%,
  height: 100%,
  fill: rgb(255, 253, 248, 215),
  stroke: 1.7pt + coral_terra,
  radius: 5pt,
  inset: 1.7mm,
)[
  #box(
    width: 100%,
    height: 100%,
    stroke: 0.75pt + calm_teal,
    radius: 3.6pt,
    inset: (x: 5.5mm, y: 6.5mm),
  )[
    #align(center)[
      // Top calm-teal series ribbon pill
      #box(
        fill: calm_teal,
        radius: 10pt,
        inset: (x: 4mm, y: 1.5mm),
      )[
        #text(size: 6.9pt, weight: "bold", tracking: 1.0pt, fill: card_cream)[KLASTOS EDUCATIONAL SERIES  •  AGES 9–14]
      ]

      #v(5.5mm)
      #set par(justify: false, leading: 0.34em)
      #text(size: 16.5pt, weight: "bold", fill: ink_charcoal)[Discovering Programming] \
      #v(1.2mm)
      #text(size: 17.6pt, weight: "bold", fill: coral_terra)[with KlastScript & Mochi]

      #v(3.2mm)
      // Playful tri-color divider (amber — coral dot — teal)
      #grid(
        columns: (20mm, 5mm, 20mm),
        align: center + horizon,
        line(length: 100%, stroke: 1.2pt + warm_amber),
        circle(radius: 1.5pt, fill: coral_terra),
        line(length: 100%, stroke: 1.2pt + calm_teal),
      )

      #v(3.2mm)
      #set par(leading: 0.45em)
      #text(size: 9.5pt, style: "italic", fill: ink_cocoa)[
        A Hands-On Guide to Algorithms, Geometry,
and Creative Coding on KlastOS
      ]

      #v(1fr)
      // Prominent Mochi Medallion with warm amber & teal accent rings
      #box(
        fill: soft_amber,
        stroke: 2.0pt + warm_amber,
        radius: 50%,
        inset: 2.3mm,
      )[
        #box(
          fill: card_cream,
          stroke: 0.9pt + calm_teal,
          radius: 50%,
          inset: 4.2mm,
          clip: true,
        )[
          #image("../assets/klastos_logo_300dpi_warmcover.png", width: 54mm)
        ]
      ]
      #v(1fr)

      // Three playful topic chips matching the interior palette
      #stack(
        dir: ltr,
        spacing: 2.4mm,
        box(fill: soft_amber, stroke: 0.6pt + warm_amber, radius: 8pt, inset: (x: 3mm, y: 1.1mm))[
          #text(size: 7.3pt, weight: "bold", fill: rgb("#703A08"))[Algorithms]
        ],
        box(fill: soft_teal, stroke: 0.6pt + calm_teal, radius: 8pt, inset: (x: 3mm, y: 1.1mm))[
          #text(size: 7.3pt, weight: "bold", fill: rgb("#114B4E"))[Geometry Lab]
        ],
        box(fill: rgb("#FCEAE6"), stroke: 0.6pt + coral_terra, radius: 8pt, inset: (x: 3mm, y: 1.1mm))[
          #text(size: 7.3pt, weight: "bold", fill: rgb("#8A2F1E"))[Games & Dice]
        ],
      )

      #v(4mm)
      #box(
        fill: coral_terra,
        stroke: 0.7pt + rgb("#A33F2B"),
        radius: 3.5pt,
        inset: (x: 5mm, y: 2.0mm),
      )[
        #text(size: 8.2pt, weight: "bold", tracking: 0.7pt, fill: card_cream)[KlastOS Educational Edition]
      ]
      #v(2.2mm)
      #text(size: 7pt, weight: "medium", fill: ink_cocoa)[CC BY-SA 4.0  •  GNU GPLv3  •  Raspberry Pi]
    ]
  ]
]
