// Light and cloud for each weather. Radiance and irradiance share one scale
// with the sun light of the scene, so a cloud, the haze in front of it and
// a wall below it can be compared directly.
//   sunTint    light of the sun at cloud height, square to its rays
//   skyTint    mean radiance arriving from above the deck
//   earthTint  radiance coming back up from the ground
//   airTint    haze at the horizon, airSun the same toward the sun
//   deck       base and top in metres, cover, extinction per metre
//   form       size of a cell in metres, carving, 0 sheet to 1 heap, uneven base
//   low        torn cloud under the deck, same order as deck
//   high       ice cloud: amount, unused, altitude, share of sunlight
//   veil       clear distance in metres, depth of the bank on the horizon,
//              distant rain, break in the deck around the sun
const golden={
 sunTint:[5.6,4.55,3.3],skyTint:[.2,.3,.46],earthTint:[.17,.15,.12],
 airTint:[.5,.56,.62],airSun:[1.42,1.03,.66],airGain:[7,7,7],dusty:1.2,
 deck:[1150,2750,.4,.02],form:[4200,.42,1,.04],low:[0,1,0,0],high:[.75,0,8200,1],veil:[42000,.02,0,0],
 soil:[.17,.15,.12],drift:[-7.5,2.6],pivot:1700,period:16
}
const storm={
 sunTint:[5.4,4.1,2.9],skyTint:[1.02,1.12,1.24],earthTint:[.05,.055,.055],
 airTint:[.29,.325,.35],airSun:[.86,.66,.47],airGain:[6,6,6],dusty:2,
 deck:[850,2350,.92,.028],form:[5200,.4,.25,.14],low:[330,760,.42,.026],high:[0,0,8000,0],veil:[12000,.035,.9,.8],
 soil:[.06,.064,.062],drift:[-9.5,3.2],pivot:1100,period:14
}
const snow={
 sunTint:[4.6,4.3,3.9],skyTint:[1.7,1.82,1.98],earthTint:[.5,.54,.6],
 airTint:[.62,.68,.76],airSun:[.98,.95,.9],airGain:[7,7,7],dusty:2,
 deck:[620,1900,1.02,.012],form:[6800,.3,.1,.1],low:[0,1,0,0],high:[0,0,8000,0],veil:[5200,.09,0,.3],
 soil:[.55,.6,.68],drift:[-6,2],pivot:900,period:18
}
const fog={
 sunTint:[4.4,3.5,2.6],skyTint:[.5,.6,.74],earthTint:[.3,.3,.29],
 airTint:[.64,.67,.69],airSun:[1.3,1.08,.8],airGain:[7,7,7],dusty:6,
 deck:[2300,3100,.52,.007],form:[3600,.4,.4,.05],low:[0,1,0,0],high:[.5,0,8200,1],veil:[9000,.17,0,.2],
 soil:[.24,.24,.23],drift:[-3,1],pivot:2500,period:20
}
const dusk={
 sunTint:[1.5,.52,.26],skyTint:[.06,.09,.19],earthTint:[.03,.03,.035],
 airTint:[.085,.1,.17],airSun:[.62,.27,.16],airGain:[60,60,60],dusty:1.4,
 deck:[1900,2900,.36,.012],form:[3900,.45,.45,.06],low:[0,1,0,0],high:[.7,0,8200,1],veil:[30000,.03,0,0],
 soil:[.03,.032,.042],drift:[-5,1.8],pivot:2300,period:18,setting:-4.2
}
export const skies=[golden,storm,snow,fog,dusk]
