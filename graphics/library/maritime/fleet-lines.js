// Hull lines of the classes that have been measured. Metres: stations run from
// amidships towards the bow, heights from the water at the load given in
// fleet-data.js.
//
// deck    height of the weather deck at the side
// fore    the raised forecastle, from the break to the stem; the deck steps up there
// half    half breadth of the deck edge
// rake    how far the stem leans out between water and deck
// tuck    the same at the stern
// ports   false for an all-welded side without scuttles
// from    the drawing or photograph that was measured
//
// Drawings were measured with a metre grid laid over them, to about 0.2 m.
export const lines={
  // Camouflage design sheets of the Bureau of Ships, profile and plan with a scale in feet: the numbers are
  // in Notices/Ship-camouflage.txt.
  Fletcher:{from:'DD445 class sheet 13D',rake:1.5,tuck:.6,ports:false,
    deck:[[-57.34,2.6],[-45,2.5],[-33,2.5],[-22,2.65],[-10,2.95],[0,3.2],[14,3.75],[22,4.1],[33,4.65],[40,5],[48,5.45],[57.34,6]],
    half:[[-57.34,.1],[-57.2,2.2],[-56.4,3.7],[-54.5,4.55],[-50,5.15],[-42,5.6],[-30,5.9],[-10,6.04],[8,6.04],[20,5.65],[30,4.8],[40,3.7],[45,2.9],[50,1.9],[55,.72],[57.34,.06]]},
  // Sheet 3D for DE 51 and the broadside photograph of USS England, 9 February 1944 (19-N). Heights lie between
  // the two, since the sheet shows her light and the photograph shows her full of oil.
  Buckley:{from:'DE51 class sheet 3D and USS England, 9 February 1944',rake:1,tuck:.4,ports:false,
    deck:[[-46.64,3.1],[-40,2.95],[-30,2.75],[-20,2.7],[-10,2.75],[0,2.85],[5,3],[10,3.2],[15,3.4],[20,3.7],[25,4],[29,4.25],[32,4.55],[37,5.05],[41.5,5.45],[46.64,6.15]],
    half:[[-46.64,.1],[-46.45,3.2],[-45.5,3.9],[-42,4.45],[-35,5],[-25,5.4],[-10,5.57],[5,5.57],[15,5.3],[25,4.55],[32,3.6],[38,2.5],[42,1.6],[45,.75],[46.64,.06]]},
  Butler:{from:'DE339 class sheet 22D and USS Samuel B. Roberts, October 1944',rake:1.1,tuck:.3,ports:false,
    deck:[[-46.64,3.35],[-35,3.3],[-25,3.3],[-10,3.3],[0,3.45],[5,3.55],[10,3.7],[15,3.9],[20,4.2],[25,4.45],[30,4.75],[35,5.2],[40,5.8],[46.64,6.6]],
    half:[[-46.64,.1],[-46.45,3.2],[-45.5,3.9],[-42,4.45],[-35,5],[-25,5.4],[-10,5.6],[5,5.6],[15,5.3],[25,4.55],[32,3.6],[38,2.5],[42,1.6],[45,.75],[46.64,.06]]}
}
lines.Cannon=lines.Buckley
/** Height of the deck amidships, where the class has been measured. */
export function freeboard(variant){
  const l=lines[variant]
  if(!l)return null
  const row=l.fore&&l.fore[0][0]<=0?l.fore:l.deck
  for(let i=1;i<row.length;i++)if(row[i][0]>=0){
    const [a,p]=row[i-1],[c,q]=row[i]
    return p+(q-p)*(0-a)/(c-a)
  }
  return null
}
