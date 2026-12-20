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
hero+='<defs><clipPath id="face"><path d="'+glyph+'"/></clipPath></defs>';
const word=["M0 0H108V24L40 105H108V132H0V108L68 27H0Z","M0 0H31V92Q31 106 46 106H61Q76 106 76 92V0H107V93Q107 132 65 132H42Q0 132 0 93Z","M0 38Q0 0 40 0H105V27H43Q31 27 31 38Q31 48 44 50L74 55Q108 60 108 93Q108 132 68 132H2V105H65Q77 105 77 94Q77 84 65 82L34 77Q0 71 0 38Z","M0 0H103V27H31V52H97V79H31V105H103V132H0Z"];
hero+='<g transform="translate(520 71) scale(1.24 1.24)" fill="#f3f3f1">'+word.map((p,i)=>`<path transform="translate(${i*125} 0)" d="${p}"/>`).join("")+'</g>';
hero+=label(520,289,"RUST PERFORMANCE TOOLKIT",32,"#d5d6d4",5.35);
hero+='<g transform="translate(88 64) scale(1 .92)">';
for(let i=7;i>0;i--)hero+=`<path d="${glyph}" transform="translate(${i*10} ${i*4})" fill="#171819" stroke="${i===7?'#eee':'#919293'}" stroke-width="1.25"/>`;
hero+=`<path d="${glyph}" fill="#232526" stroke="#eee" stroke-width="1.5"/><g clip-path="url(#face)">`;
hero+=dither(0,0,297,297,3,(x,y)=>1.17-y*.8-.3*x+.15*Math.sin((x+y)*5));
hero+='</g></g>';
// Align the strip with the lowest rear stroke of the Z.
const zBottom=64+.92*(294+7*4+1.25/2);
hero+=`<g transform="translate(1114 ${zBottom-54}) scale(-1 1)">`;
hero+=dither(0,0,594,54,3,(x,y)=>x*.95+.15*Math.cos(9*x+3*y+1),"#d3d3d3");
hero+='</g></svg>';
writeFileSync("art/zuse.svg",hero);
for(const [n,title] of ["BUILD","ALGORITHMS","CRATES","SYSTEMS"].entries()){
 const k=n+1;
 let s=open(1040,91,"Zuse · "+title);
 s+=cross(30,45);
 s+=label(68,54,title,25,"#ddd",3);
 s+=dither(505,19,490,54,3,(x,y)=>x*.95+.15*Math.cos(9*x+3*y+k), "#d3d3d3");
 s+=cross(1015,45);
 writeFileSync("art/"+title.toLowerCase()+".svg",s+"</svg>");
}
