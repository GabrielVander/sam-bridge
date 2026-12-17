// Pedido de Teste para Músico.
// Coordinates are pixels measured at 110 dpi on the original A4 page, with the
// origin at its top left corner.

#let px = 72pt / 110
#let field = sys.inputs

#set page(paper: "a4", margin: 0pt)
#set text(font: "Liberation Sans", top-edge: "cap-height", bottom-edge: "baseline")
#set par(leading: 0.51em)

// Places content so that the point (x, y) is at its `side` (left, center or
// right), halfway up its capitals.
#let at(x, y, side, body) = context {
  let size = measure(body)
  let before = if side == left { 0pt } else if side == center { size.width / 2 } else { size.width }
  place(
    top + left,
    dx: x * px - before,
    dy: y * px - size.height / 2,
    box(width: size.width, align(side, body)),
  )
}
#let label(size, x, y, body) = at(x, y, left, text(size: size * 1pt, body))
#let label-ending(size, x, y, body) = at(x, y, right, text(size: size * 1pt, body))
#let label-centred(size, x, y, body) = at(x, y, center, text(size: size * 1pt, body))

#let frame(x1, y1, x2, y2) = place(
  top + left,
  dx: x1 * px,
  dy: y1 * px,
  rect(width: (x2 - x1) * px, height: (y2 - y1) * px, stroke: 1.7pt),
)
#let rule(x1, x2, y) = place(top + left, line(start: (x1 * px, y * px), end: (x2 * px, y * px), stroke: 0.9pt))
#let checkbox(x, y, width, marked: false) = {
  place(top + left, dx: x * px, dy: y * px, rect(width: width * px, height: 17 * px, stroke: 1.2pt))
  if marked {
    place(top + left, line(start: (x * px, y * px), end: ((x + width) * px, (y + 17) * px), stroke: 1.2pt))
    place(top + left, line(start: (x * px, (y + 17) * px), end: ((x + width) * px, y * px), stroke: 1.2pt))
  }
}
#let requested = field.at("kind", default: "")
#let signature(y, body, offset: 9) = {
  rule(254, 578, y)
  rule(625, 854, y)
  label-ending(8, 252, y - offset, body)
  label-centred(8, 416, y + 8, [Nome Completo])
  label-centred(8, 740, y + 8, [Assinatura])
}

// The value written on a line that starts at x.
#let answer(x, line-y, value) = label(10, x + 5, line-y - 8, value)

// ---------- CABEÇALHO ----------
#frame(109, 63, 883, 147)
#place(top + left, line(start: (272 * px, 63 * px), end: (272 * px, 147 * px), stroke: 1.7pt))
#at(191, 105, center, image("/logo.png", width: 99pt))
#label-centred(18, 562, 105)[PEDIDO DE TESTE PARA MÚSICO]
#label-ending(4.5, 876, 139)[v2.1b]

// ---------- LOCALIDADE / DATA ----------
#frame(109, 155, 883, 231)
#rule(137, 578, 205)
#label-centred(10, 357, 195, field.at("locality", default: ""))
#label-centred(8, 357, 213)[LOCALIDADE]
#label-centred(14, 763, 190, field.at("date", default: "__/__/____"))
#label-centred(8, 763, 213)[DATA]

// ---------- IDENTIFICAÇÃO ----------
#frame(109, 237, 883, 588)
#label(11, 140, 256)[Aos irmãos Anciães e Cooperadores, a Paz de Deus. Amém!]
#label(11, 140, 277)[Através desta, apresentamos o irmão:]

#label(8, 139, 320)[NOME:]
#rule(207, 854, 329)
#answer(207, 329, field.at("student", default: ""))
#label(8, 139, 355)[COMUM \ CONGREGAÇÃO:]
#rule(254, 854, 372)
#answer(254, 372, field.at("congregation", default: ""))
#label(8, 139, 396)[PARA O \ INSTRUMENTO:]
#rule(254, 854, 413)
#answer(254, 413, field.at("instrument", default: ""))
#label(8, 139, 438)[MÉTODO DO \ INSTRUMENTO:]
#rule(254, 854, 455)
#answer(254, 455, field.at("method", default: ""))
#label(9, 139, 470)[PEDIDO:]

#checkbox(207, 479, 24, marked: requested == "youth-meeting")
#label(8, 245, 486)[TESTE PARA REUNIÃO DE JOVENS E MENORES]
#checkbox(207, 503, 24, marked: requested == "official-service")
#label(8, 245, 510)[TESTE PARA CULTO OFICIAL]
#checkbox(207, 527, 24, marked: requested == "instrument-change")
#label(8, 245, 533)[TESTE PARA TROCA DE INSTRUMENTO]
#label-ending(7.5, 551, 533)[DE:]
#rule(555, 854, 541)
#answer(555, 541, field.at("from", default: ""))
#label-ending(7.5, 551, 571)[PARA:]
#rule(555, 854, 579)
#answer(555, 579, field.at("to", default: ""))

// ---------- MINISTÉRIO LOCAL ----------
#frame(109, 597, 883, 788)
#signature(648)[ANCIÃO:]
#signature(706)[COOPERADOR:]
#signature(763)[ENCARREGADO:]

#label-centred(11, 496, 800)[Os dados abaixo serão preenchidos pelos irmãos regionais.]

// ---------- RESULTADO ----------
#frame(109, 811, 883, 861)
#label-centred(16, 228, 830)[\_\_/\_\_/\_\_\_\_]
#label-centred(6.2, 228, 851)[DATA DA REALIZAÇÃO DO EXAME]
#checkbox(437, 827, 24)
#label(11, 463, 836)[APROVADO]
#checkbox(670, 827, 24)
#label(11, 697, 836)[RETORNAR]

// ---------- TESTE COMPLEMENTAR ----------
#frame(109, 870, 883, 914)
#label-centred(9, 382, 890)[NECESSÁRIO TESTE COMPLEMENTAR PARA OFICIALIZAÇÃO?]
#checkbox(648, 882, 24)
#label(11, 675, 889)[SIM]
#checkbox(741, 882, 24)
#label(11, 768, 889)[NÃO]

// ---------- ENCARREGADOS REGIONAIS ----------
#frame(109, 922, 883, 1160)
#for y in (964, 1021, 1079, 1137) {
  signature(y, offset: 15.5)[ENCARREGADO \ REGIONAL:]
}

// ---------- RODAPÉ ----------
#frame(109, 1169, 883, 1223)
#label(8, 112, 1178)[É responsabilidade do músico que realizará o teste colher as assinaturas do ministério local.]
#label(8, 112, 1195)[No dia do teste, o aluno deverá trazer o instrumento, o método correspondente, o MSA e o hinário correspondente.]
#label(8, 112, 1212)[Se o teste for realizado com o MTS, o hinário em Dó também deverá ser trazido.]
