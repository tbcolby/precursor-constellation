// Exercise the shipped binary through the same ABI in Node and Chromium.
export function check(x,csv,night){
 const send=req=>{
    const data=new TextEncoder().encode(JSON.stringify(req));
    const ptr=x.input();new Uint8Array(x.memory.buffer,ptr,data.length).set(data);
    const n=x.call(data.length),addr=x.out();
    return JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer,addr,n)))
 };
 const assert=(cond,msg)=>{if(!cond)throw Error(msg)};
 const cases=csv.trim().split(/\r?\n/).slice(1);
 let worst=0;
 for(const line of cases){
   const c=line.split(','),[b,g,f,w,h,n,angle_mdeg,margin_pct,...expected]=c.map(Number);
   const input={body:['Canon2000D','SonyPreview'][b],glass:['Se8','Sigma600','Sigma150','Ef300','Efs55','Efs18'][g],angle_mdeg,margin_pct};
   const s=send({op:'predict',input});
   assert(s.width_mm===w&&s.height_mm===h&&s.focal_mm===f&&s.width_px===n&&s.verdict===c[15],line);
   for(const [j,key] of ['diameter_mm','diameter_px','height_pct','limit_mm','field_x_deg','field_y_deg','scale_arcsec_px'].entries()){
     const error=Math.abs(s[key]-expected[j])/Math.max(1,Math.abs(expected[j]));
     assert(error<=1e-9,line);worst=Math.max(worst,error)
   }
 }
 assert(cases.length===1020,'vector count');
 const key=k=>send({op:'key',key:k});
 assert(key('→').scene.solution.diameter_px.toFixed()==='1409','right');
 assert(key('←').scene.solution.diameter_px.toFixed()==='4771','left');
 assert(send({op:'demo',id:'invalid'})===null,'demo allowlist');
 assert(x.surface()>0&&x.surface()+8192<=x.memory.buffer.byteLength,'one-bit source');
 assert(send({op:'layout'})===null,'export only in Tiles');
 const demo=id=>send({op:'demo',id}).scene;
 assert(demo('choose').detail.includes('600 mm'),'longest fit');
 assert(key('→').scene.headline.includes('600 mm'),'lens preview');
 assert(key('\x14').scene.solution.focal_mm===2032,'preview is reversible');
 assert(demo('coast').detail.includes('assumed'),'synthetic rate');
 assert(demo('panels').diagram.boxes.length===2,'two panels');
 const second=key('→').scene;
 assert(second.diagram.selected===1,'next panel');
 const layout=send({op:'layout'});
 assert(layout.source==='simulated'&&layout.panels.length===2&&Math.abs(layout.panels[0].y_px+1503.36)<.1,'pixel center');
 assert(layout.panels[0].y_px===-layout.panels[1].y_px&&layout.panels[0].tile===1,'symmetric');
 assert(send({op:'init'}).scene.diagram.selected===1,'export side effects');
 assert(demo('wide').headline.startsWith('3 deg'),'wide field');
 key('\x13');key('\x12');key('\x12');
 const map=send({op:'layout'});
 assert(map.angle_deg===3&&map.overlap_pct_usable===45&&map.panels[map.columns].column===map.columns,'serpentine');
 for(const step of [1,1,1,1,-1]){
   key(step===1?'→':'←');
   assert(JSON.stringify(map)===JSON.stringify(send({op:'layout'})),'stable export from every selection')
 }
 assert(!JSON.stringify(map).includes('annotation'),'no private notes');

 const drill=demo('loss');
 assert(drill.headline.includes('missing')&&drill.diagram.hatch.length>0,'gap is visible');
 assert(send({op:'layout'})===null,'no partial exports');
 assert(key('\x14').scene.diagram.hatch.length===0&&send({op:'layout'}).panels.length===2,'restore');
 const unchanged=JSON.stringify(send({op:'layout'}));
 const shifted=demo('offset');
 assert(shifted.view==='Mosaic'&&send({op:'layout'})===null,'shift export');
 assert(key('\x13').offset_y===1123,'first positive gap');
 assert(key('\x13').offset_y===-1003,'first negative gap');
 assert(key('→').scene.headline==='0.00% gap','contact');
 assert(key('↑').scene.diagram.hatch.length>0,'shifted');
 key('\x12');key('\x11');key('\x14');
 assert(unchanged===JSON.stringify(send({op:'layout'})),'restored original plan');
 const pair=demo('duel');assert(pair.view==='Lab'&&pair.lines.some(t=>t.includes('36.73')&&t.includes('31.55')),'two plans');
 assert(key('↓').scene.diagram.hatch.length>0,'risk map');assert(key('↑').scene.headline===pair.headline,'back from risk');
 assert(key('\x14').scene.view==='Frame','return to frame');
 assert(demo('outages').headline.includes('31.55'),'outage');
 key('→');assert(key('\x11').scene.headline.startsWith('100.00%'),'both');
 assert(key('\x13').scene.headline.includes('31.55'),'restored one');
 assert(demo('repair').lines[0].includes('8 missing'),'repair');
 assert(key('\x13').scene.lines[0].includes('7 missing'),'priority');
 const initial=JSON.stringify(demo('repair'));demo('wide');assert(JSON.stringify(demo('repair'))===initial,'reset all');
 const time=demo('limit');
 assert(time.detail.includes('6/77')&&time.title.startsWith('ROWS'),'time');
 const center=key('\x13').scene;
 assert(center.headline!==time.headline&&center.title.startsWith('CENTER'),'route');
 assert(key('\x13').scene.headline===time.headline,'roundtrip route');
 assert(demo('cap').title.includes('PANEL LIMIT') && key('←').scene.headline.includes('600 mm'),'one panel lens');
 assert(key('\x13').scene.glass==='Sigma600','copy selection');
 assert(demo('range').lines[2].includes('77 panels') && key('\x11').scene.lines[3].includes('+10%'),'size reserve');
 const invalid=demo('recall');
 assert(invalid.status.includes('unchanged') && key('\x13').scene.title.includes('FIELD CODE'),'no effect on bad code');
 assert(key('\x12').scene.lines.includes('Canon 2000D') && key('\x13').scene.view==='Lab','fix last digit');
 assert(demo('code').detail.includes('A 1'),'two optical codes');
 for (const id of ['break','rescue']){
    demo(id);
    const study=send({op:'study'});
    assert(study.source==='simulated'&&study.interrupted.failed===2&&study.route.tiles.length===77,'combined');
    key('\x13');
    const r=send({op:'study'});
    assert(r.interrupted.failed===1&&Math.abs(r.interrupted.usable_pct-study.interrupted.usable_pct-study.interrupted.gain_pct)<1e-8,'restore prefix');
    key('\x14');assert(send({op:'study'})===null,'only in lab');
 }
 const exportCase=demo('rescue'),wire=JSON.stringify(send({op:'study'}));
 demo('duel');const priorLab=JSON.stringify(send({op:'study'}));
 assert(send({op:'checkStudy',text:wire}).b_code==='1045145','study candidate');
 assert(send({op:'resumeStudy',text:wire.replace('simulated','physical')})===null,'source gate');
 assert(JSON.stringify(send({op:'study'}))===priorLab,'preview and refusal preserve lab');
 assert(JSON.stringify(send({op:'resumeStudy',text:wire}).scene)===JSON.stringify(exportCase),'restore interrupt');
 key('\x14');assert(send({op:'resumeStudy',text:wire})===null,'no resume from Frame');
 let next=send({op:'demo',id:'link'}),trace,prior;
 for(const e of night.events){
    if(e.type==='note'){
      key('\x12');send({op:'text',text:e.text});next=key('\r')
    }else if(e.type==='cut')next=key('\x11');
    else if(e.type==='snapshot'&&e.id==='d'&&prior!==e.id||e.type==='receipt')next=key('\x13');
    else if(prior===e.id)next=send({op:'load',rows:[],night:trace});
    if(next.record){
      trace=next.record;assert(next.id==='night','rehearsal only');
      next=send({op:'commit'});
      if(['cut','note'].includes(e.type))next=send({op:'load',rows:[],night:trace});
    }
    const n=next.night,ids=mask=>Array.from({length:12},(_,i)=>i+1).filter(i=>mask&(1<<(i-1))).map(i=>'sim-'+String(i).padStart(2,'0'));
    const counts=[ids(n.captured).length,ids(n.verified).length,Number(!!n.note),n.stale];
    assert(JSON.stringify(counts)===JSON.stringify(e.expect),'event '+e.id);
    if(e.pending)assert(JSON.stringify(ids(n.captured&~n.verified))===JSON.stringify(e.pending),'pending');
    if(e.captured)assert(JSON.stringify(ids(n.captured))===JSON.stringify(e.captured),'snapshot');
    prior=e.id
 }
 send({op:'demo',id:'plate'});send({op:'text',text:'<a> "literal" 🌙'});
 const id='1234567890abcdef01234567',draft=send({op:'key',key:'\r',id,time:42});
 assert(draft.record&&key('\r')===null,'held save');
 send({op:'commit'});
 assert(send({op:'load',rows:[[id,draft.record]]})!==null,'valid plate');
 assert(send({op:'load',rows:[[id,draft.record.slice(0,-2)]]})===null,'corrupt');
 assert(send({op:'load',rows:[[id,draft.record],[id,draft.record]]})===null,'duplicate');
 assert(key('\x14').plate===draft.record,'book unchanged');
 return {vectors:cases.length,worst,events:night.events.length,panels:map.panels.length};
}
if(typeof process!=='undefined' && process.argv[2]){
 const {readFileSync:read}=await import('node:fs');
 const {instance}=await WebAssembly.instantiate(read(process.argv[2]));
 const get=name=>read(new URL('../core/tests/'+name,import.meta.url),'utf8');
 console.log(check(instance.exports,get('optics.csv'),JSON.parse(get('night.json'))));
}
