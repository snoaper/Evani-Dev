const {PI,sin,cos,hypot,abs,SQRT1_2:q}=Math

function arrow(c,kind,x,y,size,ink){
  c.save();c.translate(x,y);c.scale(size,size)
  c.fillStyle=c.strokeStyle=ink
  if(kind==='turn'){
    c.lineWidth=.39;c.beginPath();c.moveTo(.65,.98);c.lineTo(.65,-.24)
    c.bezierCurveTo(.65,-1.12,-.57,-1.12,-.57,-.24);c.lineTo(-.57,.14);c.stroke()
    c.beginPath();c.moveTo(-1.16,.02);c.lineTo(-.57,.94);c.lineTo(.025,.02);c.closePath();c.fill()
  }else if(kind==='both'){
    c.beginPath()
    for(const p of [[-1.58,0],[-.56,-.74],[-.56,-.22],[.56,-.22],[.56,-.74],[1.58,0],[.56,.74],[.56,.22],[-.56,.22],[-.56,.74]])c.lineTo(...p)
    c.closePath();c.fill()
  }else{
    c.rotate(kind==='left'?-PI/2:kind==='right'?PI/2:0)
    c.beginPath()
    for(const p of [[0,-1],[.82,-.04],[.234,-.04],[.234,1],[-.234,1],[-.234,-.04],[-.82,-.04]])c.lineTo(...p)
    c.closePath();c.fill()
  }
  c.restore()
}

export { arrow }
