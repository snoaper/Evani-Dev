// Munsell notation and reflectance in percent, as the navies published them.
// US: https://en.wikipedia.org/wiki/World_War_II_ship_camouflage_measures_of_the_United_States_Navy
// GB: Alan Raven, http://www.shipcamouflage.com/3_11.htm
const chips={
  '5-P':['5PB',8,1,55],'5-L':['5PB',7,2,35],'5-H':['5PB',6,2,28],'5-O':['5PB',5,2,17],'5-S':['5PB',4,4,11],
  '5-N':['5PB',3.4,3,9],'5-D':['N',3,0,6],BK:['5PB',2.5,0.6,3],'20-B':['5PB',3,4,5],'5-U':['N',9.4,0,80],'5 gray':['10B',6.5,1.5,44],
  'deck stain 250':['5PB',3,2],'deck stain 21':['5PB',4.5,3],
  MS1:['5PB',2.5,2],MS2:['5PB',4.5,1.25],MS3:['5BG',5.5,1.25],MS4:['5GY',6,1.5],MS4A:['5BG',7.5,1.25],
  '507A':['5PB',3.5,2],'507B':['5PB',5.5,2],'507C':['5PB',7,1.5],'pink':['5RP',5,1.5],
  'WA blue':['5B',8,2],'WA green':['5G',7,6],PB10:['7.5PB',1.5,6],B5:['10B',5,2],B6:['10B',6.2,2],
  G5:['5PB',2.8,1.5],G10:['5PB',3.5,1],B15:['7.5B',4,2],B20:['5B',5,2],G20:['5GY',5,1.8],B30:['10GY',6,1.8],G45:['10Y',6.5,2],B55:['10GY',7.5,1.5],
  white:['N',9.4,0,80]
}
// Hue circle of the Munsell book against the hue angle of CIE Lab, read at middle
// value and low chroma. Good to a few degrees, which no eye finds on a weathered plate.
const wheel=['R','YR','Y','GY','G','BG','B','PB','P','RP'],angles=[25,62,90,118,160,196,232,274,312,352,385]
function hueAngle(name){
  const [,n,letters]=/^([\d.]+)(\w+)$/.exec(name),at=wheel.indexOf(letters)+(+n-5)/10+10,i=Math.floor(at)%10,f=at%1
  return (angles[i]+(angles[i+1]-angles[i])*f)*Math.PI/180
}
export function munsell(hue,value,chroma,percent){
  const v=value,Y=percent??1.1914*v-.22533*v**2+.23352*v**3-.020484*v**4+.00081939*v**5
  const h=hue==='N'?0:hueAngle(hue),c=chroma*(/B$|P/.test(hue)?4.6:5.2),y=(10*v+16)/116
  const lab=t=>t>6/29?t**3:3*(6/29)**2*(t-4/29)
  const X=.9505*lab(y+c*Math.cos(h)/500),Q=lab(y),Z=1.089*lab(y-c*Math.sin(h)/200),k=Y/100/Q
  return [3.2406*X-1.5372*Q-.4986*Z,-.9689*X+1.8758*Q+.0415*Z,.0557*X-.204*Q+1.057*Z].map(n=>Math.max(.004,n*k))
}
const mixed=new Map()
export function paintNamed(name){
  if(Array.isArray(name))return name
  if(!mixed.has(name)){
    if(!chips[name])throw Error('No paint called '+name)
    mixed.set(name,munsell(...chips[name]))
  }
  return mixed.get(name)
}
