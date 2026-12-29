// Bays across, storeys up. The recess is in metres.
export const opening={half:.205,head:.835,sill:.185,door:.163}
export const recess=.3
export const bayMetres=3.18,storeyMetres=3.25

const draw=(id,a,b,m)=>(id*a+b)%m
// 0 dressed stone, 1 lime render, 2 brick with stone dressings.
export const wallKind=id=>{const q=draw(id,617,331,1009);return q<655?0:q<952?1:2}
// A linear base colour for the stone of one address. Lutetian limestone runs
// from honey to pale cream, and to grey where it has not been cleaned.
const beds=[[.60,.485,.325],[.655,.565,.415],[.56,.47,.335],[.69,.615,.475],[.50,.435,.33],[.62,.525,.375],[.455,.41,.325]]
const renders=[[.70,.64,.52],[.655,.60,.50],[.70,.655,.565],[.64,.55,.42],[.58,.545,.475],[.66,.565,.47]]
export function quarry(id){
  const q=draw(id,389,57,997),kind=wallKind(id)
  const [r,g,b]=kind===1?renders[q%renders.length]:beds[q%beds.length]
  const k=.86+.2*draw(id,271,19,887)/887
  return [r*k,g*k,b*k]
}
// How long since the last cleaning, 0 fresh to 1 black.
export const neglect=id=>{const q=draw(id,151,73,881)/881;return .16+.78*q*q}

export const windowLot=(seed,j,f)=>(seed*59+j*83+f*211+j*f*31+(seed%13)*j*7)%1021
// Which colour of louvred shutter a wall has, or -1 for none.
export const shutterWall=seed=>{const q=(seed*433+97)%1013;return q<436?q%6:-1}
// 0 folded back, 1 one leaf closed, 2 both closed, 3 taken down.
export const shutterState=lot=>{const q=lot%20;return q<3?3:q<5?2:q<6?1:0}
export const shutterPaint=[0xd6d3c6,0xbfbfb5,0xa7ada3,0x909b8f,0xdfdbce,0xb3b1a1]
// A continuous balcony runs along the noble floor and under the roof.
export const balconyFloor=(id,f,n)=>n>2&&(f===1||f===n-1&&id%5!==1)
