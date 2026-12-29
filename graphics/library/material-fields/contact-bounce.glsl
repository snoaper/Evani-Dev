 #include <aomap_fragment>
 reflectedLight.indirectDiffuse*=cover;
 reflectedLight.indirectSpecular*=cover*cover;
 reflectedLight.directDiffuse*=.62+.38*cover;
 reflectedLight.directSpecular*=.52+.48*cover;
