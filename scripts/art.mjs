// Vector type and a 4x4 ordered dither. No fonts or images to fetch.
import {writeFileSync} from "node:fs";
const mono="ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";
const open=(w,h,title)=>`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" role="img"><title>${title}</title><rect width="100%" height="100%" fill="#111213"/>`;
const label=(x,y,t,size=13,color="#eee",spacing=1.8)=>`<text x="${x}" y="${y}" font-family="${mono}" fill="${color}" font-size="${size}" letter-spacing="${spacing}">${t}</text>`;
// Use the workflow labels' natural monospace spacing throughout.
const heading=(x,y,text,size=21)=>label(x,y,text,size,"#f2f2f2",0);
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
const bannerWidth=1200, bannerPitch=3;
const subtitleSize=34, stripWidth=594, stripHeight=54;
// Match the subtitle's ink width and keep the dither on whole cells.
const heroCenter=817, heroWidth=163*bannerPitch, wordScale=heroWidth/478;
const inset=27, sectionStripLeft=bannerWidth-inset-stripWidth;
const strip=(x,y,width=stripWidth)=>dither(x,y,width,stripHeight,bannerPitch,
  (u,v)=>u*.95+.15*Math.cos(9*u+3*v+1),"#d3d3d3");
let hero=open(bannerWidth,428,"Zuse · Rust performance toolkit");
hero+='<defs><clipPath id="face"><path d="'+glyph+'"/></clipPath></defs>';
const word=["M0 0H108V24L40 105H108V132H0V108L68 27H0Z","M0 0H31V92Q31 106 46 106H61Q76 106 76 92V0H107V93Q107 132 65 132H42Q0 132 0 93Z","M0 38Q0 0 40 0H105V27H43Q31 27 31 38Q31 48 44 50L74 55Q108 60 108 93Q108 132 68 132H2V105H65Q77 105 77 94Q77 84 65 82L34 77Q0 71 0 38Z","M0 0H103V27H31V52H97V79H31V105H103V132H0Z"];
hero+=`<g transform="translate(${heroCenter-heroWidth/2} 92) scale(${wordScale})" fill="#f3f3f1">`+word.map((p,i)=>`<path transform="translate(${i*125} 0)" d="${p}"/>`).join("")+'</g>';
hero+=heading(heroCenter,280,"Rust Performance Toolkit",subtitleSize).replace("<text ", `<text text-anchor="middle" textLength="${heroWidth+4}" lengthAdjust="spacingAndGlyphs" `);
hero+='<g transform="translate(88 64) scale(1 .92)">';
for(let i=7;i>0;i--)hero+=`<path d="${glyph}" transform="translate(${i*10} ${i*4})" fill="#171819" stroke="${i===7?'#eee':'#919293'}" stroke-width="1.25"/>`;
hero+=`<path d="${glyph}" fill="#232526" stroke="#eee" stroke-width="1.5"/><g clip-path="url(#face)">`;
hero+=dither(0,0,297,297,3,(x,y)=>1.17-y*.8-.3*x+.15*Math.sin((x+y)*5));
hero+='</g></g>';
// Align the strip with the lowest rear stroke of the Z.
const zBottom=64+.92*(294+7*4+1.25/2);
hero+=`<g transform="translate(${heroCenter+heroWidth/2} ${zBottom-stripHeight}) scale(-1 1)">`;
hero+=strip(0,0,heroWidth);
hero+='</g></svg>';
writeFileSync("art/zuse.svg",hero);
// Vary density by category while sharing the same pixel grid and insets.
const sections = {
 Build: (u,v)=>u+.36*(v-.45)+.12*Math.cos(12*u-4*v),
 Algorithms: (u,v)=>.13+.84*u+.36*Math.cos(6.28*(v-.5)+2.7*Math.sin(9*u)),
 Crates: (u,v)=>.10+.95*u+.20*((Math.floor(u*11)+Math.floor(v*3))%2 ? 1 : -1),
 Systems: (u,v)=>u+.24*Math.cos(15*v+.75)+.14*Math.sin(21*u+4*v),
};
for(const [title,shade] of Object.entries(sections)){
 const height=stripHeight+2*inset;
 let s=open(bannerWidth,height,"Zuse · "+title);
 s+=heading(inset,height/2+12,title,subtitleSize);
 s+=dither(sectionStripLeft,inset,stripWidth,stripHeight,bannerPitch,shade,"#d3d3d3");
 writeFileSync("art/"+title.toLowerCase()+".svg",s+"</svg>");
}

// Keep the original README tree and its two text columns in a scalable image.
const routes = [
  ["Build", "Tune Cargo and compiler settings"],
  ["Algorithms", "Select a page of results with zsort"],
  ["Crates", "Parse product records with zjson-parse"],
  ["Systems", "Reuse buffers across HTTP requests"],
];
const flowPatternHeight=228;
let flow = open(bannerWidth, flowPatternHeight+2*inset, "Zuse · Four ways to speed up a Rust application");
flow += '<desc>Tune Cargo, select results with zsort, parse with zjson-parse and reuse HTTP buffers.</desc>';
flow += `<g transform="translate(${inset} ${inset})">`;
flow += heading(0,20,"Zuse");
flow += '<g transform="translate(-39 -18)">';
flow += '<g shape-rendering="crispEdges">';
flow += '<path d="M53 50v119" stroke="#aaa" stroke-width="2"/>';
for (const [i,[name,example]] of routes.entries()) {
  const y=67+i*34;
  flow+=`<path d="M52 ${y}h35 M105 ${y-12}h-7v24h7 M252 ${y-12}h7v24h-7" fill="none" stroke="#aaa" stroke-width="2"/>`;
  flow+=heading(114,y+7,name);
  flow+=label(285,y+7,example,20,"#cdcdcd",0);
}
flow+='<path shape-rendering="geometricPrecision" d="M433 189v21m-7-7 7 7 7-7" fill="none" stroke="#ddd" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>';
flow+=label(285,242,"Faster Rust application",21,"#f3f3f3",.25);
// Use the same width and pixel grid as the main banner.
flow+="</g></g></g>";
flow+=dither(sectionStripLeft,inset,stripWidth,flowPatternHeight,bannerPitch,(x,y)=>1.75*x-.85+.25*Math.cos(6*y+1)+.11*Math.sin(15*x-9*y),"#d3d3d3");
writeFileSync("art/workflow-tree.svg",flow+"</svg>");
