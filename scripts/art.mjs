// Vector type, registration marks and a 4x4 ordered dither. No fonts or images to fetch.
import {writeFileSync} from "node:fs";
const mono="ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";
const open=(w,h,title)=>`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" role="img"><title>${title}</title><rect width="100%" height="100%" fill="#111213"/>`;
const label=(x,y,t,size=13,color="#eee",spacing=1.8)=>`<text x="${x}" y="${y}" font-family="${mono}" fill="${color}" font-size="${size}" letter-spacing="${spacing}">${t}</text>`;
const path=(d,c,w=1)=>`<path d="${d}" fill="none" stroke="${c}" stroke-width="${w}"/>`;
const cross=(x,y)=>path(`M${x-6} ${y}h12m-6 -6v12`,"#888");
const bayer=[0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5];
function dither(x,y,w,h,pitch,shade,ink="#f5f6f5"){
 let d="";
 for(let j=0;j<h/pitch;j++)for(let i=0;i<w/pitch;i++){
  if(shade(i*pitch/w,j*pitch/h)>(bayer[(j%4)*4+i%4]+.5)/16)
   d+=`M${x+i*pitch} ${y+j*pitch}h${pitch}v${pitch}h-${pitch}Z`;
 }
 return `<path fill="${ink}" d="${d}"/>`;
}
const glyph="M0 0H295V58L103 225H295V294H0V234L190 69H0Z";
let hero=open(1200,428,"Zuse · Rust performance toolkit");
hero+='<defs><pattern id="pins" width="20" height="20" patternUnits="userSpaceOnUse"><circle r=".95" cx="10" cy="10" fill="#434446"/></pattern><clipPath id="face"><path d="'+glyph+'"/></clipPath></defs>';
hero+='<rect x="575" y="10" width="608" height="408" fill="url(#pins)"/>';
hero+=path("M42 49H549M42 374H549M610 49H1150M610 374H1150","#444");
hero+=label(43,83,"Z  /  01—04",14,"#e6e6e6",2.1)+label(408,83,"RUST   ■■■□",14,"#aaa");
const word=["M0 0H108V24L40 105H108V132H0V108L68 27H0Z","M0 0H31V92Q31 106 46 106H61Q76 106 76 92V0H107V93Q107 132 65 132H42Q0 132 0 93Z","M0 38Q0 0 40 0H105V27H43Q31 27 31 38Q31 48 44 50L74 55Q108 60 108 93Q108 132 68 132H2V105H65Q77 105 77 94Q77 84 65 82L34 77Q0 71 0 38Z","M0 0H103V27H31V52H97V79H31V105H103V132H0Z"];
hero+='<g transform="translate(43 133) scale(1.054 1.05)" fill="#f3f3f1">'+word.map((p,i)=>`<path transform="translate(${i*125} 0)" d="${p}"/>`).join("")+'</g>';
hero+=label(43,317,"RUST PERFORMANCE TOOLKIT",19,"#d5d6d4",2.5);
hero+=dither(43,350,501,12,3,(x)=>1-x,"#c8c8c8");
hero+=label(646,84,"+  Z1",12,"#c3c3c3")+label(1090,355,"Z4  +",12,"#c3c3c3");
hero+=cross(610,49)+cross(610,374)+cross(1150,49)+cross(1150,374);
hero+=path("M670 340L1110 235 M670 190L1110 85 M757 30V390M1040 30V390","#525252");
hero+='<g transform="matrix(1 -.23 0 .91 692 138)">';
for(let i=7;i>0;i--)hero+=`<path d="${glyph}" transform="translate(${i*11} ${-i*9})" fill="#171819" stroke="${i===7?'#eee':'#919293'}" stroke-width="1.25"/>`;
hero+=`<path d="${glyph}" fill="#232526" stroke="#eee" stroke-width="2"/><g clip-path="url(#face)">`;
hero+=dither(0,0,297,297,3,(x,y)=>1.17-y*.8-.3*x+.15*Math.sin((x+y)*5));
hero+='</g></g></svg>';
writeFileSync("art/zuse.svg",hero);
for(const [n,title] of ["BUILD","ALGORITHMS","CRATES","SYSTEMS"].entries()){
 const k=n+1;
 let s=open(1040,91,"Z"+k+" · "+title);
 s+=label(25,56,"Z"+k,35,"#fafafa",0)+path("M99 20V71","#686868");
 s+=label(129,53,title,21,"#ddd",3);
 s+=dither(505,19,490,54,3,(x,y)=>x*.95+.15*Math.cos(9*x+3*y+k), "#d3d3d3");
 s+=cross(1015,45);
 writeFileSync("art/z"+k+".svg",s+"</svg>");
}
