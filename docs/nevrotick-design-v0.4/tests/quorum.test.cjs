'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const M = require('../src/model.js');
const V = require('../src/views.js');
const edit = () => M.reduce(M.initialState(),{type:'quorum-open'});
const draft = (state,value) => M.reduce(state,{type:'quorum-draft',value});
const evidence = (state,value) => M.reduce(state,{type:'sample-quorum-evidence',value});
const apply = state => M.reduce(state,{type:'quorum-apply'});
const deliver = (state,value='confirmed') => { const selected=M.reduce(state,{type:'sample-quorum-response',value}); return M.reduce(selected,{type:'quorum-deliver',snapshot:M.quorumReadbackFixture(selected)}); };

test('default is three; fourth fresh dissenting group remains in the working population',()=>{
  const state = edit(), p=M.quorumPolicy(state);
  assert.equal(state.quorum.saved,3);assert.equal(p.working,4);assert.equal(p.required,3);assert.equal(p.agreementMet,true);
  assert.equal(state.scenario.sources[3].role,'Not used');assert.equal(state.scenario.sources[3].working,true);
  assert.match(V.quorumSettings(state),/Current range: 1–4/);
});
test('Apply accepts equality, refuses one above W and saves without creating fresh agreement',()=>{
  let s=apply(draft(edit(),'5'));assert.equal(s.quorum.phase,'idle');assert.equal(s.quorum.saved,3);assert.equal(s.quorum.draft,'5');assert.match(s.quorum.error,/no greater than 4/);
  s=apply(draft(edit(),'4'));assert.equal(s.quorum.phase,'pending');assert.equal(s.quorum.saved,3);assert.equal(M.quorumPolicy(s,true).working,4);
  s=deliver(s);assert.equal(s.quorum.saved,4);assert.equal(s.quorum.phase,'idle');assert.equal(s.quorum.selectionPending,true);
  assert.equal(M.quorumPolicy(s).agreementMet,false);assert.equal(M.quorumPolicy(s).agreement,3);
  assert.match(M.presentState(s).scenario.title,/Waiting for fresh/);
  s=evidence(s,'five');assert.equal(M.quorumPolicy(s).required,4);assert.equal(M.quorumPolicy(s).agreementMet,true);
});
test('default quorum permits unanimous three and refuses only two of three witnesses',()=>{
  const unanimous=evidence(edit(),'three'), p=M.quorumPolicy(unanimous);
  assert.equal(unanimous.quorum.saved,3);assert.equal(p.working,3);assert.equal(p.agreement,3);assert.equal(p.required,3);assert.equal(p.agreementMet,true);
  assert.equal(M.presentState(unanimous).scenario.tone,'good');
  const missing=edit();missing.scenario.sources[2].working=false;
  const refused=M.quorumPolicy(missing);assert.equal(refused.working,3);assert.equal(refused.agreement,2);assert.equal(refused.required,3);assert.equal(refused.agreementMet,false);
  assert.equal(missing.quorum.saved,3);assert.notEqual(M.presentState(missing).scenario.tone,'good');
});
test('source loss keeps saved quorum when W falls below q or the ordinary two-group minimum',()=>{
  for (const sample of ['two','one','none','unknown','checking']) {
    const s=evidence(edit(),sample), p=M.quorumPolicy(s), shown=M.presentState(s);
    assert.equal(s.quorum.saved,3,sample);assert.equal(p.agreementMet,false,sample);
    assert.notEqual(shown.scenario.tone,'good',sample);assert.equal(shown.scenario.offset,null,sample);assert.equal(shown.scenario.agree,0,sample);
    assert.match(V.simpleStatus({...s,mode:'simple'}),/Saved NTS quorum|Last confirmed NTS quorum/);
  }
  assert.equal(M.quorumPolicy(evidence(evidence(edit(),'three'),'scenario')).agreementMet,true);
});
test('q=2 permits two unanimous groups after a fresh selection; W=1 and W=0 refuse q=1',()=>{
  let s=apply(draft(evidence(edit(),'two'),'2'));assert.equal(s.quorum.phase,'pending');
  s=deliver(s);assert.equal(s.quorum.saved,2);assert.equal(s.quorum.selectionPending,true);assert.equal(M.quorumPolicy(s).agreementMet,false);
  s=evidence(s,'two');const p=M.quorumPolicy(s);
  assert.equal(p.working,2);assert.equal(p.agreement,2);assert.equal(p.required,2);assert.equal(p.agreementMet,true);assert.equal(M.presentState(s).scenario.tone,'good');
  for (const sample of ['one','none']) {
    const refused=apply(draft(evidence(edit(),sample),'1'));
    assert.equal(refused.quorum.phase,'idle',sample);assert.equal(refused.quorum.saved,3,sample);assert.match(refused.quorum.error,/at least 2/,sample);
    assert.match(V.quorumSettings(refused),/No valid value is available with fewer than 2/);
  }
});
test('quorum accepts only bounded positive whole-number text at the real reducer',()=>{
  for (const bad of ['', '0','-1','1.5','1e0',' 2','2 ','03','16','NaN','Infinity','<b>2</b>',null,2]) {
    const s=apply(draft(edit(),bad));assert.equal(s.quorum.saved,3,String(bad));assert.notEqual(s.quorum.phase,'pending',String(bad));
  }
  let s=edit();s.scenario.sources=Array.from({length:16},(_,i)=>({...s.scenario.sources[0],id:'s'+i,operator:'g'+i,groupId:'g'+i}));
  assert.match(V.quorumSettings(s),/Current range: 1–15\./);assert.doesNotMatch(V.quorumSettings(s),/Current range: 1–16/);
  s=apply(draft(s,'15'));assert.equal(s.quorum.phase,'pending');
});
test('explicit lower quorum still requires strict majority and two working groups',()=>{
  let s=deliver(apply(draft(edit(),'1')));assert.equal(s.quorum.saved,1);assert.match(V.simpleSettings({...s,mode:'simple'}),/1 · custom/);
  s=evidence(s,'two');assert.equal(M.quorumPolicy(s).required,2);assert.equal(M.quorumPolicy(s).agreementMet,true);
  s=evidence(s,'one');assert.equal(M.quorumPolicy(s).agreementMet,false);assert.equal(s.quorum.saved,1);
  assert.match(V.quorumSettings(draft(edit(),'2')),/Below the default/);
});
test('aliases and excluded protocol, stale, unauthenticated or disabled rows add no votes',()=>{
  const s=edit(), original=s.scenario.sources.map(x=>({...x}));
  s.scenario.sources=[original[0],{...original[1],groupId:original[0].groupId},{...original[2],protocol:'NTP'},{...original[3],protocol:'Roughtime'}, {...original[0],id:'stale',groupId:'stale',measurementHistorical:true},{...original[0],id:'failed',groupId:'failed',authenticated:false},{...original[0],id:'disabled',groupId:'disabled',enabled:false},{...original[0],id:'unmapped',groupId:''}];
  assert.equal(M.quorumPolicy(s).working,1);
});
test('source preview removals reduce proposed W; additions cannot supply evidence or be committed by quorum',()=>{
  let s=M.reduce(edit(),{type:'remove-source',id:'delta'});s=draft(s,'2');
  assert.equal(M.quorumPolicy(s).working,4);assert.equal(M.quorumPolicy(s,true).working,3);
  s=M.reduce(s,{type:'add-draft',raw:{name:'Added',host:'new.example',protocol:'NTS',port:'4460'}});
  assert.equal(M.quorumPolicy(s,true).working,3);s=deliver(apply(s));
  assert.equal(s.quorum.saved,2);assert.equal(s.drafts.length,2);assert.equal(s.scenario.sources.length,4);
});
test('availability or source preview change during pending rejects stale request and retains draft',()=>{
  let s=apply(draft(evidence(edit(),'five'),'4'));s=evidence(s,'three');s=deliver(s);
  assert.equal(s.quorum.saved,3);assert.equal(s.quorum.draft,'4');assert.equal(s.quorum.result,'stale');assert.equal(s.quorum.phase,'idle');
  s=apply(draft(edit(),'2'));s=M.reduce(s,{type:'remove-source',id:'delta'});s=deliver(s);assert.equal(s.quorum.result,'stale');assert.equal(s.quorum.saved,3);
  s=deliver(apply(draft(edit(),'2')),'stale');assert.equal(s.quorum.result,'stale-policy');assert.equal(s.quorum.phase,'unknown');assert.equal(s.quorum.draft,'2');
});
test('managed, unavailable and wrong-context direct actions cannot authorize a save',()=>{
  for (const sample of ['unknown','checking']) assert.equal(apply(draft(evidence(edit(),sample),'2')).quorum.phase,'idle');
  let s=draft(edit(),'2');s=M.reduce(s,{type:'sample-quorum-permission',value:'managed'});assert.equal(apply(s).quorum.saved,3);assert.equal(apply(s).quorum.phase,'idle');
  s=apply(draft(edit(),'2'));s=M.reduce(s,{type:'sample-quorum-permission',value:'managed'});s=deliver(s);assert.equal(s.quorum.saved,3);assert.equal(s.quorum.result,'stale');
  s=draft(M.initialState(),'2');assert.equal(apply(s).quorum.phase,'idle');
});
test('denied and cancelled results preserve prior saved policy and the editable draft',()=>{
  for (const response of ['cancelled','refused']) {
    const s=deliver(apply(draft(edit(),'2')),response);assert.equal(s.quorum.saved,3);assert.equal(s.quorum.draft,'2');assert.equal(s.quorum.result,response);assert.equal(s.quorum.phase,'idle');
  }
});
test('unknown save blocks retry and requires explicit readback with no blind resubmission',()=>{
  let s=deliver(apply(draft(edit(),'2')),'unknown');const unknown=s;
  assert.equal(s.quorum.phase,'unknown');assert.equal(apply(s),s);assert.equal(s.quorum.saved,3);
  assert.equal(M.quorumPolicy(s).agreementMet,false);assert.match(V.quorumSettings(s),/Last confirmed NTS quorum/);
  s=M.reduce(s,{type:'quorum-reconcile'});s=deliver(s,'confirmed');assert.equal(s.quorum.saved,2);assert.equal(s.quorum.result,'reconciled-current');
  s=M.reduce(unknown,{type:'quorum-reconcile'});s=deliver(s,'refused');assert.equal(s.quorum.saved,3);assert.equal(s.quorum.result,'reconciled-current');assert.equal(s.quorum.draft,'2');
});
test('draft survives navigation/mode changes and reset warns; cancellation and default are drafts',()=>{
  let s=draft(edit(),'2');s=M.reduce(s,{type:'view-mode',mode:'simple'});assert.equal(s.quorum.draft,'2');assert.equal(s.quorum.saved,3);
  assert.match(V.simpleSettings(s),/Quorum draft not applied/);assert.ok(!V.simpleSettings(s).includes('id="nts-quorum"'));
  s=M.reduce(s,{type:'reset'});assert.equal(s.leaveGuard.kind,'reset');s=M.reduce(s,{type:'cancel-reset'});assert.equal(s.quorum.draft,'2');
  s=M.reduce(s,{type:'quorum-cancel'});assert.equal(s.quorum.draft,'3');
  s=deliver(apply(draft(edit(),'2')));s=M.reduce(s,{type:'quorum-default'});assert.equal(s.quorum.saved,2);assert.equal(s.quorum.draft,'3');
});
test('raw count cannot override disagreement or inactive/stale service evidence',()=>{
  assert.equal(M.quorumPolicy(evidence(edit(),'split')).agreementMet,false);
  for (const id of ['ntp','stale','service-stopped','resume','roughtime']) {
    const s=M.reduce(M.initialState(id),{type:'quorum-open'});assert.equal(apply(draft(s,'2')).quorum.phase,'idle',id);
  }
  let s=M.reduce(M.initialState('stale'),{type:'quorum-open'});s=evidence(s,'five');assert.equal(M.quorumPolicy(s).working,null);
});
test('validation starts neutral, appears on blur/apply and clears after correction without announcing typing',()=>{
  let s=draft(edit(),'5');assert.equal(s.quorum.error,'');assert.match(V.quorumSettings(s),/aria-invalid="false"/);
  s=M.reduce(s,{type:'quorum-blur'});assert.ok(s.quorum.error);assert.match(V.quorumSettings(s),/quorum-range quorum-error/);
  s=draft(s,'2');assert.equal(s.quorum.error,'');assert.match(V.quorumSettings(s),/aria-describedby="quorum-hint quorum-range"/);
  assert.ok(!V.quorumSettings(s).includes('id="quorum-error" class="field-error" role="alert"'));
});

// These consumers previously derive their icon/incident from the scenario ID.
test('quorum loss reaches tray and notification consumers without a green icon',()=>{
  let s=evidence(edit(),'two');assert.equal(M.trayPresentation(s).kind,'attention');
  assert.equal(M.notificationCandidate(s).key,'nts-quorum-unavailable');
  assert.equal(M.notificationCandidate(s).persistent,true);
  s=M.reduce(s,{type:'sample-notification-persistent',value:true});s=M.reduce(s,{type:'notification-observe'});
  assert.ok(s.notifications.current);s=M.reduce(s,{type:'notification-open',id:s.notifications.current.id});
  assert.equal(s.settingsSection,'quorum');assert.equal(s.mode,'power');
});

test('oversized or wrong-shaped input cannot apply an earlier valid draft',()=>{
  for (const value of ['1'.repeat(33), {}, 2]) {
    let s=draft(edit(),'2');s=draft(s,value);s=apply(s);assert.equal(s.quorum.phase,'idle');assert.equal(s.quorum.saved,3);assert.ok(s.quorum.inputRejected);
    s=draft(s,'2');assert.equal(apply(s).quorum.phase,'pending');
  }
});
test('separate NTP profile keeps its own fixture minimum',()=>{
  let s=deliver(apply(draft(edit(),'1')));s=M.reduce(s,{type:'scenario',id:'ntp'});
  assert.equal(s.quorum.saved,1);assert.equal(M.presentState(s).scenario.minimum,2);
  assert.equal(M.quorumPolicy(s).ordinary,false);
});

test('settings exposes observed agreement and ambiguity separately from requirements',()=>{
  const split=evidence(edit(),'split');const view=V.quorumSettings(split);
  assert.match(view,/4 working independent NTS groups/);assert.match(view,/3 agreeing groups required/);
  assert.match(view,/2 groups share a candidate region/);assert.match(view,/competing regions make selection ambiguous/);
  const waiting=deliver(apply(draft(edit(),'2')));assert.match(V.quorumSettings(waiting),/3 groups share a candidate region/);
  assert.match(V.quorumSettings(waiting),/Fresh selection is pending/);
});

test('removing only the fourth dissenter leaves default three unanimous groups healthy',()=>{
  for (const patch of [{enabled:false},{working:false},{groupId:'Operator A'}]) {
    let s=edit();Object.assign(s.scenario.sources[3],patch);
    assert.equal(M.quorumPolicy(s).working,3);assert.equal(M.quorumPolicy(s).agreement,3);assert.equal(M.quorumPolicy(s).agreementMet,true);
    assert.equal(s.quorum.saved,3);assert.equal(M.presentState(s).scenario.tone,'good');assert.notEqual(M.trayPresentation(s).kind,'attention');
  }
  const blocked=M.initialState('blocked');blocked.scenario.sources[3].working=false;assert.equal(M.presentState(blocked).scenario.id,'blocked');
});
test('losing a required witness denies default agreement despite three working groups',()=>{
  for (const patch of [{enabled:false},{working:false},{groupId:'Operator A'}]) {
    const s=edit();Object.assign(s.scenario.sources[1],patch);const p=M.quorumPolicy(s);
    assert.equal(p.working,3);assert.equal(p.agreement,2);assert.equal(p.required,3);assert.equal(p.agreementMet,false);
    assert.equal(s.quorum.saved,3);assert.notEqual(M.presentState(s).scenario.tone,'good');assert.equal(M.trayPresentation(s).kind,'attention');
  }
});
test('majority keeps all eight fresh groups before filtering disagreement',()=>{
  const s=edit();s.scenario.sources=Array.from({length:8},(_,i)=>({...s.scenario.sources[0],id:'group-'+i,operator:'Operator '+i,groupId:'Operator '+i}));
  s.scenario.groups=3;s.scenario.agreementGroupIds=['Operator 0','Operator 1','Operator 2'];
  let p=M.quorumPolicy(s);assert.equal(p.working,8);assert.equal(p.agreement,3);assert.equal(p.required,5);assert.equal(p.agreementMet,false);
  s.scenario.groups=5;s.scenario.agreementGroupIds=['Operator 0','Operator 1','Operator 2','Operator 3','Operator 4'];
  p=M.quorumPolicy(s);assert.equal(p.working,8);assert.equal(p.agreement,5);assert.equal(p.required,5);assert.equal(p.agreementMet,true);
});
test('unavailable candidate witnesses cannot survive through an old published count',()=>{
  let s=deliver(apply(draft(edit(),'1')));s=evidence(s,'scenario');
  s.scenario.sources[1].enabled=false;s.scenario.sources[2].working=false;
  const p=M.quorumPolicy(s);assert.equal(p.working,2);assert.equal(p.agreement,1);assert.equal(p.required,2);assert.equal(p.agreementMet,false);
  assert.notEqual(M.presentState(s).scenario.tone,'good');
});

test('stale or cancelled readback cannot restore authoritative policy or enable a blind retry',()=>{
  for (const response of ['stale','cancelled','unknown']) {
    let s=deliver(apply(draft(edit(),'2')),'unknown');s=M.reduce(s,{type:'quorum-reconcile'});s=deliver(s,response);
    assert.equal(s.quorum.phase,'unknown');assert.equal(s.quorum.draft,'2');assert.ok(s.quorum.pending);
    assert.equal(M.quorumPolicy(s).agreementMet,false);assert.equal(apply(s),s);
  }
  const s=deliver(apply(draft(edit(),'2')),'stale');assert.equal(s.quorum.phase,'unknown');
  assert.notEqual(M.presentState(s).scenario.tone,'good');assert.equal(M.quorumPolicy(s).agreementMet,false);
});

test('readback needs an explicit current value and revision, independently of the attempted value',()=>{
  let s=deliver(apply(draft(edit(),'2')),'stale');s=M.reduce(s,{type:'quorum-reconcile'});s=M.reduce(s,{type:'sample-quorum-response',value:'confirmed'});
  const missing=M.reduce(s,{type:'quorum-deliver'});assert.equal(missing.quorum.phase,'unknown');assert.equal(missing.quorum.saved,3);
  for (const snapshot of [{value:3,revision:1},{value:4,revision:1},{value:4,revision:0},{value:16,revision:7}]) assert.equal(M.reduce(s,{type:'quorum-deliver',snapshot}).quorum.phase,'unknown');
  const current=M.reduce(s,{type:'quorum-deliver',snapshot:{value:4,revision:7}});
  assert.equal(current.quorum.saved,4);assert.equal(current.quorum.revision,7);assert.equal(current.quorum.draft,'2');
  assert.equal(current.quorum.result,'reconciled-current');assert.equal(M.quorumPolicy(current).agreementMet,false);
  assert.match(V.quorumSettings(current),/not whether the earlier request applied it/);
});
