//! Embedded WebView dump scripts and native role mapping for gallery parity.

use omnilet_displaylist::NodeRole;
use omnilet_hmi_render::dynamic::DynamicNode;

pub(super) const RELOAD_JS: &str = "(function(){window.__omniletDumpRun=1;location.reload();return true;})()";
pub(super) const READY_JS: &str = "(function(){return {tag:'ready',run:!!window.__omniletDumpRun,ok:document.readyState==='complete'&&!!document.querySelector('.omnilet-root')};})()";
pub(super) const DUMP_TREE_JS: &str = r#"(function(){
  var root=document.querySelector('.omnilet-root');
  if(!root) throw new Error('missing omnilet-root');
  function hexColor(value){
    var m=/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([0-9.]+))?\)/.exec(value);
    if(!m) return null;
    if(m[4]!==undefined && Number(m[4])===0) return null;
    function hex(n){ return Number(n).toString(16).padStart(2,'0'); }
    return '#'+hex(m[1])+hex(m[2])+hex(m[3]);
  }
  function dump(el){
    var rect=el.getBoundingClientRect();
    var style=getComputedStyle(el);
    var children=Array.from(el.children);
    var tag=el.tagName.toLowerCase();
    var role=tag==='button'?'button':tag==='input'?'input':tag==='span'?'text':tag==='canvas'?'canvas':'box';
    var leafText=children.length===0&&role!=='input'&&role!=='canvas'?(el.textContent||'').trim():null;
    var hasText=leafText!==null||role==='input';
    var textRect=leafText!==null&&leafText!==''?(function(){
      var pl=parseFloat(style.paddingLeft),pr=parseFloat(style.paddingRight),pt=parseFloat(style.paddingTop),pb=parseFloat(style.paddingBottom);
      return [Math.round(rect.x+pl),Math.round(rect.y+pt),Math.round(rect.width-pl-pr),Math.round(rect.height-pt-pb)];
    })():null;
    var border=(function(){
      var shadow=style.boxShadow;
      if(!shadow||shadow==='none') return {color:null,width:null};
      var cm=/rgba?\([^)]*\)/.exec(shadow);
      var wm=/0px 0px 0px (\d+)px/.exec(shadow);
      if(!cm||!wm) return {color:null,width:null};
      var color=hexColor(cm[0]);
      var width=Number(wm[1]);
      if(!color||width<=0) return {color:null,width:null};
      return {color:color,width:width};
    })();
    var outline=(function(){
      if(style.outlineStyle==='none') return {width:0,color:null};
      var width=Math.round(parseFloat(style.outlineWidth));
      if(!isFinite(width)||width<=0) return {width:0,color:null};
      return {width:width,color:hexColor(style.outlineColor)};
    })();
    return {
      role:role,
      text:leafText===''?null:leafText,
      rect:[Math.round(rect.x),Math.round(rect.y),Math.round(rect.width),Math.round(rect.height)],
      text_rect:textRect,
      background:hexColor(style.backgroundColor),
      border_color:border.color,
      border_width:border.width,
      outline_width:outline.width,
      outline_color:outline.color,
      text_color:hasText?hexColor(style.color):null,
      font_size:hasText?Math.round(parseFloat(style.fontSize)):null,
      children:children.map(dump)
    };
  }
  return dump(root);
})()"#;

pub(super) const HELPERS_JS: &str = r#"
  function byText(sel,label){
    var list=Array.from(document.querySelectorAll(sel));
    return list.find(function(e){return (e.textContent||'').trim()===label;});
  }
  function click(label){
    var b=byText('button',label);
    if(!b) throw new Error('missing button '+label);
    b.click();
  }
  function field(){
    var el=document.querySelector('input[placeholder="First field"]');
    if(!el) throw new Error('missing first field');
    return el;
  }
"#;

pub(super) fn native_role(node: &DynamicNode) -> &'static str {
    if node.input.is_some() {
        return "input";
    }
    match node.role {
        NodeRole::Box => "box",
        NodeRole::Text => "text",
        NodeRole::Button => "button",
        NodeRole::Canvas => "canvas",
    }
}
