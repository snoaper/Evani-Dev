attribute vec4 spot,burn;
  varying vec3 ray,flame,power;
  varying float reach,core;
  void main(){
    flame=(viewMatrix*vec4(spot.xyz,1.)).xyz;
    reach=spot.w;core=burn.w;power=burn.rgb;
    float d=length(flame);
    if(d>reach*1.03){
      // Face the lamp and cover the ball of lit air exactly.
      vec3 to=flame/d,side=normalize(abs(to.y)<.99?cross(to,vec3(0.,1.,0.)):vec3(1.,0.,0.));
      ray=flame+(side*position.x+cross(side,to)*position.y)*(2.*reach/sqrt(1.-reach*reach/(d*d)));
      gl_Position=projectionMatrix*vec4(ray,1.);
    }else{
      // The camera is inside it, so the air is lit wherever one looks.
      gl_Position=vec4(position.xy*2.,.5,1.);
      ray=vec3((gl_Position.xy+vec2(projectionMatrix[2][0],projectionMatrix[2][1]))/vec2(projectionMatrix[0][0],projectionMatrix[1][1]),-1.);
    }
  }
