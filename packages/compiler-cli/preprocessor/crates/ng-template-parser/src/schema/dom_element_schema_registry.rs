//! Port of upstream `schema/dom_element_schema_registry.ts`: the DOM schema of known elements,
//! their properties and events, and the [`ElementSchemaRegistry`] built on it.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/schema/dom_element_schema_registry.ts

use std::collections::HashSet;
use std::sync::OnceLock;

use indexmap::{IndexMap, IndexSet};

use crate::core::{SchemaMetadata, SecurityContext, CUSTOM_ELEMENTS_SCHEMA, NO_ERRORS_SCHEMA};
use crate::expression_parser::lexer::js_number_to_string;
use crate::ml_parser::tags::{is_ng_container, is_ng_content, is_ng_template, split_ns_name};
use crate::schema::dom_security_schema::{
    check_security_context, MATH_ML_NAMESPACE, SVG_NAMESPACE,
};
use crate::schema::element_schema_registry::{
    ElementSchemaRegistry, NormalizedStyleValue, StyleValue, ValidationResult,
};
use crate::util::{dash_case_to_camel_case, js_trim};

const BOOLEAN: &str = "boolean";
const NUMBER: &str = "number";
const STRING: &str = "string";
const OBJECT: &str = "object";

/// `splitNsName` without `fatal`, which never fails.
fn split_ns_name_lenient(tag_name: &str) -> (Option<&str>, &str) {
    split_ns_name(tag_name, false).unwrap_or((None, tag_name))
}

/// `normalizeTagName`: lower-cases `tag_name` and keeps only the `svg` and `math` namespace
/// prefixes, which the schema keys carry.
fn normalize_tag_name(tag_name: &str) -> String {
    let tag_name_lower = tag_name.to_lowercase();
    let (ns, name) = split_ns_name_lenient(&tag_name_lower);

    match ns {
        Some(ns) if ns == SVG_NAMESPACE || ns == MATH_ML_NAMESPACE => format!(":{ns}:{name}"),
        _ => name.to_string(),
    }
}

/// This array represents the DOM schema. It encodes inheritance, properties, and events.
///
/// ## Overview
///
/// Each line represents one kind of element. The `element_inheritance` and properties are joined
/// using `element_inheritance|properties` syntax.
///
/// ## Element Inheritance
///
/// The `element_inheritance` can be further subdivided as `element1,element2,...^parentElement`.
/// Here the individual elements are separated by `,` (commas). Every element in the list
/// has identical properties.
///
/// An `element` may inherit additional properties from `parentElement` If no `^parentElement` is
/// specified then `""` (blank) element is assumed.
///
/// NOTE: The blank element inherits from root `[Element]` element, the super element of all
/// elements.
///
/// NOTE an element prefix such as `:svg:` has no special meaning to the schema.
///
/// ## Properties
///
/// Each element has a set of properties separated by `,` (commas). Each property can be prefixed
/// by a special character designating its type:
///
/// - (no prefix): property is a string.
/// - `*`: property represents an event.
/// - `!`: property is a boolean.
/// - `#`: property is a number.
/// - `%`: property is an object.
///
/// ## Query
///
/// The class creates an internal squas representation which allows to easily answer the query of
/// if a given property exist on a given element.
///
/// NOTE: We don't yet support querying for types or events.
/// NOTE: This schema is auto extracted from `schema_extractor.ts` located in the test folder,
///       see dom_element_schema_registry_spec.ts
//
// =================================================================================================
// =================================================================================================
// =========== S T O P   -  S T O P   -  S T O P   -  S T O P   -  S T O P   -  S T O P  ===========
// =================================================================================================
// =================================================================================================
//
//                       DO NOT EDIT THIS DOM SCHEMA WITHOUT A SECURITY REVIEW!
//
// Newly added properties must be security reviewed and assigned an appropriate SecurityContext in
// dom_security_schema.rs. Reach out to mprobst & rjamet for details.
//
// =================================================================================================
#[rustfmt::skip]
pub const SCHEMA: &[&str] = &[
    concat!(
        "[Element]|textContent,%ariaActiveDescendantElement,%ariaAtomic,%ariaAutoComplete,%ariaBusy,%ariaChecked,%ariaColCount,%ariaColIndex,%ariaColIndexText,%ariaColSpan,%ariaControlsElements,%ariaCurrent,%ariaDescribedByElements,%ariaDescription,%ariaDetailsElements,%ariaDisabled,%ariaErrorMessageElements,%ariaExpanded,%ariaFlowToElements,%ariaHasPopup,%ariaHidden,%ariaInvalid,%ariaKeyShortcuts,%ariaLabel,%ariaLabelledByElements,%ariaLevel,%ariaLive,%ariaModal,%ariaMultiLine,%ariaMultiSelectable,%ariaOrientation,%ariaOwnsElements,%ariaPlaceholder,%ariaPosInSet,%ariaPressed,%ariaReadOnly,%ariaRelevant,%ariaRequired,%ariaRoleDescription,%ariaRowCount,%ariaRowIndex,%ariaRowIndexText,%ariaRowSpan,%ariaSelected,%ariaSetSize,%ariaSort,%ariaValueMax,%ariaValueMin,%ariaValueNow,%ariaValueText,%classList,className,elementTiming,id,innerHTML,*beforecopy,*beforecut,*beforepaste,*fullscreenchange,*fullscreenerror,*search,*webkitfullscreenchange,*webkitfullscreenerror,outerHTML,%part,#scrollLeft,#scrollTop,slot",
        // added manually to avoid breaking changes
        ",*message,*mozfullscreenchange,*mozfullscreenerror,*mozpointerlockchange,*mozpointerlockerror,*webglcontextcreationerror,*webglcontextlost,*webglcontextrestored",
    ),
    "[HTMLElement]^[Element]|accessKey,autocapitalize,!autofocus,contentEditable,dir,!draggable,enterKeyHint,!hidden,!inert,innerText,inputMode,lang,nonce,*abort,*animationend,*animationiteration,*animationstart,*auxclick,*beforexrselect,*blur,*cancel,*canplay,*canplaythrough,*change,*click,*close,*contextmenu,*copy,*cuechange,*cut,*dblclick,*drag,*dragend,*dragenter,*dragleave,*dragover,*dragstart,*drop,*durationchange,*emptied,*ended,*error,*focus,*formdata,*gotpointercapture,*input,*invalid,*keydown,*keypress,*keyup,*load,*loadeddata,*loadedmetadata,*loadstart,*lostpointercapture,*mousedown,*mouseenter,*mouseleave,*mousemove,*mouseout,*mouseover,*mouseup,*mousewheel,*paste,*pause,*play,*playing,*pointercancel,*pointerdown,*pointerenter,*pointerleave,*pointermove,*pointerout,*pointerover,*pointerrawupdate,*pointerup,*progress,*ratechange,*reset,*resize,*scroll,*securitypolicyviolation,*seeked,*seeking,*select,*selectionchange,*selectstart,*slotchange,*stalled,*submit,*suspend,*timeupdate,*toggle,*transitioncancel,*transitionend,*transitionrun,*transitionstart,*volumechange,*waiting,*webkitanimationend,*webkitanimationiteration,*webkitanimationstart,*webkittransitionend,*wheel,outerText,popover,!spellcheck,%style,#tabIndex,title,!translate,virtualKeyboardPolicy",
    "abbr,address,article,aside,b,bdi,bdo,cite,content,code,dd,dfn,dt,em,figcaption,figure,footer,header,hgroup,i,kbd,main,mark,nav,noscript,rb,rp,rt,rtc,ruby,s,samp,search,section,small,strong,sub,sup,u,var,wbr^[HTMLElement]|accessKey,autocapitalize,!autofocus,contentEditable,dir,!draggable,enterKeyHint,!hidden,innerText,inputMode,lang,nonce,*abort,*animationend,*animationiteration,*animationstart,*auxclick,*beforexrselect,*blur,*cancel,*canplay,*canplaythrough,*change,*click,*close,*contextmenu,*copy,*cuechange,*cut,*dblclick,*drag,*dragend,*dragenter,*dragleave,*dragover,*dragstart,*drop,*durationchange,*emptied,*ended,*error,*focus,*formdata,*gotpointercapture,*input,*invalid,*keydown,*keypress,*keyup,*load,*loadeddata,*loadedmetadata,*loadstart,*lostpointercapture,*mousedown,*mouseenter,*mouseleave,*mousemove,*mouseout,*mouseover,*mouseup,*mousewheel,*paste,*pause,*play,*playing,*pointercancel,*pointerdown,*pointerenter,*pointerleave,*pointermove,*pointerout,*pointerover,*pointerrawupdate,*pointerup,*progress,*ratechange,*reset,*resize,*scroll,*securitypolicyviolation,*seeked,*seeking,*select,*selectionchange,*selectstart,*slotchange,*stalled,*submit,*suspend,*timeupdate,*toggle,*transitioncancel,*transitionend,*transitionrun,*transitionstart,*volumechange,*waiting,*webkitanimationend,*webkitanimationiteration,*webkitanimationstart,*webkittransitionend,*wheel,outerText,!spellcheck,%style,#tabIndex,title,!translate,virtualKeyboardPolicy",
    "media^[HTMLElement]|!autoplay,!controls,%controlsList,%crossOrigin,#currentTime,!defaultMuted,#defaultPlaybackRate,!disableRemotePlayback,!loop,!muted,*encrypted,*waitingforkey,#playbackRate,preload,!preservesPitch,src,%srcObject,#volume",
    ":svg:^[HTMLElement]|!autofocus,nonce,*abort,*animationend,*animationiteration,*animationstart,*auxclick,*beforexrselect,*blur,*cancel,*canplay,*canplaythrough,*change,*click,*close,*contextmenu,*copy,*cuechange,*cut,*dblclick,*drag,*dragend,*dragenter,*dragleave,*dragover,*dragstart,*drop,*durationchange,*emptied,*ended,*error,*focus,*formdata,*gotpointercapture,*input,*invalid,*keydown,*keypress,*keyup,*load,*loadeddata,*loadedmetadata,*loadstart,*lostpointercapture,*mousedown,*mouseenter,*mouseleave,*mousemove,*mouseout,*mouseover,*mouseup,*mousewheel,*paste,*pause,*play,*playing,*pointercancel,*pointerdown,*pointerenter,*pointerleave,*pointermove,*pointerout,*pointerover,*pointerrawupdate,*pointerup,*progress,*ratechange,*reset,*resize,*scroll,*securitypolicyviolation,*seeked,*seeking,*select,*selectionchange,*selectstart,*slotchange,*stalled,*submit,*suspend,*timeupdate,*toggle,*transitioncancel,*transitionend,*transitionrun,*transitionstart,*volumechange,*waiting,*webkitanimationend,*webkitanimationiteration,*webkitanimationstart,*webkittransitionend,*wheel,%style,#tabIndex",
    ":svg:graphics^:svg:|",
    ":svg:animation^:svg:|*begin,*end,*repeat",
    ":svg:geometry^:svg:|",
    ":svg:componentTransferFunction^:svg:|",
    ":svg:gradient^:svg:|",
    ":svg:textContent^:svg:graphics|",
    ":svg:textPositioning^:svg:textContent|",
    "a^[HTMLElement]|charset,coords,download,hash,host,hostname,href,hreflang,name,password,pathname,ping,port,protocol,referrerPolicy,rel,%relList,rev,search,shape,target,text,type,username",
    "area^[HTMLElement]|alt,coords,download,hash,host,hostname,href,!noHref,password,pathname,ping,port,protocol,referrerPolicy,rel,%relList,search,shape,target,username",
    "audio^media|",
    "br^[HTMLElement]|clear",
    "base^[HTMLElement]|href,target",
    "body^[HTMLElement]|aLink,background,bgColor,link,*afterprint,*beforeprint,*beforeunload,*blur,*error,*focus,*hashchange,*languagechange,*load,*message,*messageerror,*offline,*online,*pagehide,*pageshow,*popstate,*rejectionhandled,*resize,*scroll,*storage,*unhandledrejection,*unload,text,vLink",
    "button^[HTMLElement]|!disabled,formAction,formEnctype,formMethod,!formNoValidate,formTarget,name,popoverTargetAction,%popoverTargetElement,type,value",
    "canvas^[HTMLElement]|#height,#width",
    "content^[HTMLElement]|select",
    "dl^[HTMLElement]|!compact",
    "data^[HTMLElement]|value",
    "datalist^[HTMLElement]|",
    "details^[HTMLElement]|!open",
    "dialog^[HTMLElement]|!open,returnValue",
    "dir^[HTMLElement]|!compact",
    "div^[HTMLElement]|align",
    "embed^[HTMLElement]|align,height,name,src,type,width",
    "fieldset^[HTMLElement]|!disabled,name",
    "font^[HTMLElement]|color,face,size",
    "form^[HTMLElement]|acceptCharset,action,autocomplete,encoding,enctype,method,name,!noValidate,target",
    "frame^[HTMLElement]|frameBorder,longDesc,marginHeight,marginWidth,name,!noResize,scrolling,src",
    "frameset^[HTMLElement]|cols,*afterprint,*beforeprint,*beforeunload,*blur,*error,*focus,*hashchange,*languagechange,*load,*message,*messageerror,*offline,*online,*pagehide,*pageshow,*popstate,*rejectionhandled,*resize,*scroll,*storage,*unhandledrejection,*unload,rows",
    "geolocation^[HTMLElement]|accuracymode,!autolocate,*location,*promptaction,*promptdismiss,*validationstatuschange,!watch",
    "hr^[HTMLElement]|align,color,!noShade,size,width",
    "head^[HTMLElement]|",
    "h1,h2,h3,h4,h5,h6^[HTMLElement]|align",
    "html^[HTMLElement]|version",
    "iframe^[HTMLElement]|align,allow,!allowFullscreen,!allowPaymentRequest,csp,!credentialless,frameBorder,height,loading,longDesc,marginHeight,marginWidth,name,referrerPolicy,%sandbox,scrolling,src,srcdoc,width",
    "img^[HTMLElement]|align,alt,border,%crossOrigin,decoding,#height,#hspace,!isMap,loading,longDesc,lowsrc,name,referrerPolicy,sizes,src,srcset,useMap,#vspace,#width",
    "input^[HTMLElement]|accept,align,alt,autocomplete,!checked,!defaultChecked,defaultValue,dirName,!disabled,%files,formAction,formEnctype,formMethod,!formNoValidate,formTarget,#height,!incremental,!indeterminate,max,#maxLength,min,#minLength,!multiple,name,pattern,placeholder,popoverTargetAction,%popoverTargetElement,!readOnly,!required,selectionDirection,#selectionEnd,#selectionStart,#size,src,step,type,useMap,value,%valueAsDate,#valueAsNumber,#width",
    "li^[HTMLElement]|type,#value",
    "label^[HTMLElement]|htmlFor",
    "legend^[HTMLElement]|align",
    "link^[HTMLElement]|as,charset,%crossOrigin,!disabled,href,hreflang,imageSizes,imageSrcset,integrity,media,referrerPolicy,rel,%relList,rev,%sizes,target,type",
    "map^[HTMLElement]|name",
    "marquee^[HTMLElement]|behavior,bgColor,direction,height,#hspace,#loop,#scrollAmount,#scrollDelay,!trueSpeed,#vspace,width",
    "menu^[HTMLElement]|!compact",
    "meta^[HTMLElement]|content,httpEquiv,media,name,scheme",
    "meter^[HTMLElement]|#high,#low,#max,#min,#optimum,#value",
    "ins,del^[HTMLElement]|cite,dateTime",
    "ol^[HTMLElement]|!compact,!reversed,#start,type",
    "object^[HTMLElement]|align,archive,border,code,codeBase,codeType,data,!declare,height,#hspace,name,standby,type,useMap,#vspace,width",
    "optgroup^[HTMLElement]|!disabled,label",
    "option^[HTMLElement]|!defaultSelected,!disabled,label,!selected,text,value",
    "output^[HTMLElement]|defaultValue,%htmlFor,name,value",
    "p^[HTMLElement]|align",
    "param^[HTMLElement]|name,type,value,valueType",
    "picture^[HTMLElement]|",
    "pre^[HTMLElement]|#width",
    "progress^[HTMLElement]|#max,#value",
    "q,blockquote,cite^[HTMLElement]|",
    "script^[HTMLElement]|!async,charset,%crossOrigin,!defer,event,htmlFor,integrity,!noModule,%referrerPolicy,src,text,type",
    "select^[HTMLElement]|autocomplete,!disabled,#length,!multiple,name,!required,#selectedIndex,#size,value",
    "selectedcontent^[HTMLElement]|",
    "slot^[HTMLElement]|name",
    "source^[HTMLElement]|#height,media,sizes,src,srcset,type,#width",
    "span^[HTMLElement]|",
    "style^[HTMLElement]|!disabled,media,type",
    "search^[HTMLELement]|",
    "caption^[HTMLElement]|align",
    "th,td^[HTMLElement]|abbr,align,axis,bgColor,ch,chOff,#colSpan,headers,height,!noWrap,#rowSpan,scope,vAlign,width",
    "col,colgroup^[HTMLElement]|align,ch,chOff,#span,vAlign,width",
    "table^[HTMLElement]|align,bgColor,border,%caption,cellPadding,cellSpacing,frame,rules,summary,%tFoot,%tHead,width",
    "tr^[HTMLElement]|align,bgColor,ch,chOff,vAlign",
    "tfoot,thead,tbody^[HTMLElement]|align,ch,chOff,vAlign",
    "template^[HTMLElement]|",
    "textarea^[HTMLElement]|autocomplete,#cols,defaultValue,dirName,!disabled,#maxLength,#minLength,name,placeholder,!readOnly,!required,#rows,selectionDirection,#selectionEnd,#selectionStart,value,wrap",
    "time^[HTMLElement]|dateTime",
    "title^[HTMLElement]|text",
    "track^[HTMLElement]|!default,kind,label,src,srclang",
    "ul^[HTMLElement]|!compact,type",
    "unknown^[HTMLElement]|",
    "video^media|!disablePictureInPicture,#height,*enterpictureinpicture,*leavepictureinpicture,!playsInline,poster,#width",
    ":svg:a^:svg:graphics|",
    ":svg:animate^:svg:animation|",
    ":svg:animateMotion^:svg:animation|",
    ":svg:animateTransform^:svg:animation|",
    ":svg:circle^:svg:geometry|",
    ":svg:clipPath^:svg:graphics|",
    ":svg:defs^:svg:graphics|",
    ":svg:desc^:svg:|",
    ":svg:discard^:svg:|",
    ":svg:ellipse^:svg:geometry|",
    ":svg:feBlend^:svg:|",
    ":svg:feColorMatrix^:svg:|",
    ":svg:feComponentTransfer^:svg:|",
    ":svg:feComposite^:svg:|",
    ":svg:feConvolveMatrix^:svg:|",
    ":svg:feDiffuseLighting^:svg:|",
    ":svg:feDisplacementMap^:svg:|",
    ":svg:feDistantLight^:svg:|",
    ":svg:feDropShadow^:svg:|",
    ":svg:feFlood^:svg:|",
    ":svg:feFuncA^:svg:componentTransferFunction|",
    ":svg:feFuncB^:svg:componentTransferFunction|",
    ":svg:feFuncG^:svg:componentTransferFunction|",
    ":svg:feFuncR^:svg:componentTransferFunction|",
    ":svg:feGaussianBlur^:svg:|",
    ":svg:feImage^:svg:|",
    ":svg:feMerge^:svg:|",
    ":svg:feMergeNode^:svg:|",
    ":svg:feMorphology^:svg:|",
    ":svg:feOffset^:svg:|",
    ":svg:fePointLight^:svg:|",
    ":svg:feSpecularLighting^:svg:|",
    ":svg:feSpotLight^:svg:|",
    ":svg:feTile^:svg:|",
    ":svg:feTurbulence^:svg:|",
    ":svg:filter^:svg:|",
    ":svg:foreignObject^:svg:graphics|",
    ":svg:g^:svg:graphics|",
    ":svg:image^:svg:graphics|decoding",
    ":svg:line^:svg:geometry|",
    ":svg:linearGradient^:svg:gradient|",
    ":svg:mpath^:svg:|",
    ":svg:marker^:svg:|",
    ":svg:mask^:svg:|",
    ":svg:metadata^:svg:|",
    ":svg:path^:svg:geometry|",
    ":svg:pattern^:svg:|",
    ":svg:polygon^:svg:geometry|",
    ":svg:polyline^:svg:geometry|",
    ":svg:radialGradient^:svg:gradient|",
    ":svg:rect^:svg:geometry|",
    ":svg:svg^:svg:graphics|#currentScale,#zoomAndPan",
    ":svg:script^:svg:|type",
    ":svg:set^:svg:animation|",
    ":svg:stop^:svg:|",
    ":svg:style^:svg:|!disabled,media,title,type",
    ":svg:switch^:svg:graphics|",
    ":svg:symbol^:svg:|",
    ":svg:tspan^:svg:textPositioning|",
    ":svg:text^:svg:textPositioning|",
    ":svg:textPath^:svg:textContent|",
    ":svg:title^:svg:|",
    ":svg:use^:svg:graphics|",
    ":svg:view^:svg:|#zoomAndPan",
    "data^[HTMLElement]|value",
    "keygen^[HTMLElement]|!autofocus,challenge,!disabled,form,keytype,name",
    "menuitem^[HTMLElement]|type,label,icon,!disabled,!checked,radiogroup,!default",
    "summary^[HTMLElement]|",
    "time^[HTMLElement]|dateTime",
    ":svg:cursor^:svg:|",
    ":math:^[HTMLElement]|!autofocus,nonce,*abort,*animationend,*animationiteration,*animationstart,*auxclick,*beforeinput,*beforematch,*beforetoggle,*beforexrselect,*blur,*cancel,*canplay,*canplaythrough,*change,*click,*close,*contentvisibilityautostatechange,*contextlost,*contextmenu,*contextrestored,*copy,*cuechange,*cut,*dblclick,*drag,*dragend,*dragenter,*dragleave,*dragover,*dragstart,*drop,*durationchange,*emptied,*ended,*error,*focus,*formdata,*gotpointercapture,*input,*invalid,*keydown,*keypress,*keyup,*load,*loadeddata,*loadedmetadata,*loadstart,*lostpointercapture,*mousedown,*mouseenter,*mouseleave,*mousemove,*mouseout,*mouseover,*mouseup,*mousewheel,*paste,*pause,*play,*playing,*pointercancel,*pointerdown,*pointerenter,*pointerleave,*pointermove,*pointerout,*pointerover,*pointerrawupdate,*pointerup,*progress,*ratechange,*reset,*resize,*scroll,*scrollend,*securitypolicyviolation,*seeked,*seeking,*select,*selectionchange,*selectstart,*slotchange,*stalled,*submit,*suspend,*timeupdate,*toggle,*transitioncancel,*transitionend,*transitionrun,*transitionstart,*volumechange,*waiting,*webkitanimationend,*webkitanimationiteration,*webkitanimationstart,*webkittransitionend,*wheel,%style,#tabIndex",
    ":math:math^:math:|",
    ":math:maction^:math:|",
    ":math:menclose^:math:|",
    ":math:merror^:math:|",
    ":math:mfenced^:math:|",
    ":math:mfrac^:math:|",
    ":math:mi^:math:|",
    ":math:mmultiscripts^:math:|",
    ":math:mn^:math:|",
    ":math:mo^:math:|",
    ":math:mover^:math:|",
    ":math:mpadded^:math:|",
    ":math:mphantom^:math:|",
    ":math:mroot^:math:|",
    ":math:mrow^:math:|",
    ":math:ms^:math:|",
    ":math:mspace^:math:|",
    ":math:msqrt^:math:|",
    ":math:mstyle^:math:|",
    ":math:msub^:math:|",
    ":math:msubsup^:math:|",
    ":math:msup^:math:|",
    ":math:mtable^:math:|",
    ":math:mtd^:math:|",
    ":math:mtext^:math:|",
    ":math:mtr^:math:|",
    ":math:munder^:math:|",
    ":math:munderover^:math:|",
    ":math:semantics^:math:|",
];

/// Attribute names mapped to the DOM property a binding to them targets (`_ATTR_TO_PROP`), in
/// upstream's insertion order.
pub const ATTR_TO_PROP: &[(&str, &str)] = &[
    ("class", "className"),
    ("for", "htmlFor"),
    ("formaction", "formAction"),
    ("innerHtml", "innerHTML"),
    ("readonly", "readOnly"),
    ("tabindex", "tabIndex"),
    // https://www.w3.org/TR/wai-aria-1.3/#accessibilityroleandproperties-correspondence
    ("aria-activedescendant", "ariaActiveDescendantElement"),
    ("aria-atomic", "ariaAtomic"),
    ("aria-autocomplete", "ariaAutoComplete"),
    ("aria-busy", "ariaBusy"),
    ("aria-checked", "ariaChecked"),
    ("aria-colcount", "ariaColCount"),
    ("aria-colindex", "ariaColIndex"),
    ("aria-colindextext", "ariaColIndexText"),
    ("aria-colspan", "ariaColSpan"),
    ("aria-controls", "ariaControlsElements"),
    ("aria-current", "ariaCurrent"),
    ("aria-describedby", "ariaDescribedByElements"),
    ("aria-description", "ariaDescription"),
    ("aria-details", "ariaDetailsElements"),
    ("aria-disabled", "ariaDisabled"),
    ("aria-errormessage", "ariaErrorMessageElements"),
    ("aria-expanded", "ariaExpanded"),
    ("aria-flowto", "ariaFlowToElements"),
    ("aria-haspopup", "ariaHasPopup"),
    ("aria-hidden", "ariaHidden"),
    ("aria-invalid", "ariaInvalid"),
    ("aria-keyshortcuts", "ariaKeyShortcuts"),
    ("aria-label", "ariaLabel"),
    ("aria-labelledby", "ariaLabelledByElements"),
    ("aria-level", "ariaLevel"),
    ("aria-live", "ariaLive"),
    ("aria-modal", "ariaModal"),
    ("aria-multiline", "ariaMultiLine"),
    ("aria-multiselectable", "ariaMultiSelectable"),
    ("aria-orientation", "ariaOrientation"),
    ("aria-owns", "ariaOwnsElements"),
    ("aria-placeholder", "ariaPlaceholder"),
    ("aria-posinset", "ariaPosInSet"),
    ("aria-pressed", "ariaPressed"),
    ("aria-readonly", "ariaReadOnly"),
    ("aria-required", "ariaRequired"),
    ("aria-roledescription", "ariaRoleDescription"),
    ("aria-rowcount", "ariaRowCount"),
    ("aria-rowindex", "ariaRowIndex"),
    ("aria-rowindextext", "ariaRowIndexText"),
    ("aria-rowspan", "ariaRowSpan"),
    ("aria-selected", "ariaSelected"),
    ("aria-setsize", "ariaSetSize"),
    ("aria-sort", "ariaSort"),
    ("aria-valuemax", "ariaValueMax"),
    ("aria-valuemin", "ariaValueMin"),
    ("aria-valuenow", "ariaValueNow"),
    ("aria-valuetext", "ariaValueText"),
];

/// `_ATTR_TO_PROP.get(name)`.
fn attr_to_prop(name: &str) -> Option<&'static str> {
    ATTR_TO_PROP
        .iter()
        .find(|(attr, _)| *attr == name)
        .map(|(_, prop)| *prop)
}

/// `_PROP_TO_ATTR.get(name)`.
///
/// Upstream builds `_PROP_TO_ATTR` with
/// `Array.from(_ATTR_TO_PROP).reduce((inverted, [propertyName, attributeName]) =>
/// inverted.set(propertyName, attributeName))`, whose destructuring names the `[attribute,
/// property]` entries the wrong way round: the "inverted" map holds the same `attribute ->
/// property` entries as `_ATTR_TO_PROP`. That is preserved here.
fn prop_to_attr(name: &str) -> Option<&'static str> {
    attr_to_prop(name)
}

/// The DOM [`ElementSchemaRegistry`] (`DomElementSchemaRegistry`), built from [`SCHEMA`].
#[derive(Debug)]
pub struct DomElementSchemaRegistry {
    /// Element name (lower-cased) to its properties and their types, in schema order.
    schema: IndexMap<String, IndexMap<String, &'static str>>,
    /// We don't allow binding to events for security reasons. Allowing event bindings would
    /// almost certainly introduce bad XSS vulnerabilities. Instead, we store events in a separate
    /// schema.
    event_schema: IndexMap<String, IndexSet<String>>,
    /// Union of all events in `event_schema`, built lazily by `is_known_event_of_any_element`.
    /// Since events bubble, any known event can be observed on any element, regardless of its
    /// tag.
    all_known_events: OnceLock<HashSet<String>>,
}

impl Default for DomElementSchemaRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl DomElementSchemaRegistry {
    pub fn new() -> Self {
        let mut schema: IndexMap<String, IndexMap<String, &'static str>> = IndexMap::new();
        let mut event_schema: IndexMap<String, IndexSet<String>> = IndexMap::new();
        for encoded_type in SCHEMA {
            let mut type_: IndexMap<String, &'static str> = IndexMap::new();
            let mut events: IndexSet<String> = IndexSet::new();
            let (str_type, str_properties) =
                encoded_type.split_once('|').unwrap_or((encoded_type, ""));
            let (type_names, super_name) = match str_type.split_once('^') {
                Some((type_names, super_name)) => (type_names, Some(super_name)),
                None => (str_type, None),
            };
            // Upstream registers the (shared, still empty) type under each name first and fills
            // it afterwards; no name inherits from itself, so filling it first is equivalent.
            // `superName && this._schema.get(superName.toLowerCase())`.
            let super_key = super_name
                .filter(|name| !name.is_empty())
                .map(str::to_lowercase);
            if let Some(super_type) = super_key.as_ref().and_then(|key| schema.get(key)) {
                for (prop, value) in super_type {
                    type_.insert(prop.clone(), *value);
                }
            }
            if let Some(super_events) = super_key.as_ref().and_then(|key| event_schema.get(key)) {
                for super_event in super_events {
                    events.insert(super_event.clone());
                }
            }
            for property in str_properties.split(',') {
                let Some(first) = property.chars().next() else {
                    continue;
                };
                let rest = &property[first.len_utf8()..];
                match first {
                    '*' => {
                        events.insert(rest.to_string());
                    }
                    '!' => {
                        type_.insert(rest.to_string(), BOOLEAN);
                    }
                    '#' => {
                        type_.insert(rest.to_string(), NUMBER);
                    }
                    '%' => {
                        type_.insert(rest.to_string(), OBJECT);
                    }
                    _ => {
                        type_.insert(property.to_string(), STRING);
                    }
                }
            }
            for tag in type_names.split(',') {
                // `Map.set` on an existing key keeps the key's position, as `IndexMap::insert`.
                schema.insert(tag.to_lowercase(), type_.clone());
                event_schema.insert(tag.to_lowercase(), events.clone());
            }
        }
        Self {
            schema,
            event_schema,
            all_known_events: OnceLock::new(),
        }
    }

    /// The properties of `tag_name`, falling back to those of `unknown`.
    fn element_properties(&self, normalized_tag: &str) -> &IndexMap<String, &'static str> {
        self.schema
            .get(normalized_tag)
            .unwrap_or_else(|| &self.schema["unknown"])
    }

    /// `allKnownAttributesOfElement`: the properties of `tag_name` (of `unknown` if the element
    /// is not known), converted to attribute names.
    pub fn all_known_attributes_of_element(&self, tag_name: &str) -> Vec<&str> {
        let normalized_tag = normalize_tag_name(tag_name);
        let element_properties = self.element_properties(&normalized_tag);
        // Convert properties to attributes.
        element_properties
            .keys()
            .map(|prop| prop_to_attr(prop).unwrap_or(prop.as_str()))
            .collect()
    }

    /// `allKnownEventsOfElement`: the events of `tag_name`, empty if the element is not known.
    pub fn all_known_events_of_element(&self, tag_name: &str) -> Vec<&str> {
        let normalized_tag = normalize_tag_name(tag_name);
        self.event_schema
            .get(&normalized_tag)
            .map(|events| events.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    /// `isKnownEventOfAnyElement`: whether any element of the schema has the event `event_name`.
    pub fn is_known_event_of_any_element(&self, event_name: &str) -> bool {
        let all_known_events = self.all_known_events.get_or_init(|| {
            self.event_schema
                .values()
                .flat_map(|events| events.iter().cloned())
                .collect()
        });
        // The schema stores event names in lowercase, but some events have camelCase names at
        // runtime (e.g. the vendor-prefixed `webkitAnimationEnd`), so compare ignoring case.
        all_known_events.contains(&event_name.to_lowercase())
    }
}

impl ElementSchemaRegistry for DomElementSchemaRegistry {
    fn has_property(
        &self,
        tag_name: &str,
        prop_name: &str,
        schema_metas: &[SchemaMetadata],
    ) -> bool {
        if schema_metas
            .iter()
            .any(|schema| schema.name == NO_ERRORS_SCHEMA.name)
        {
            return true;
        }

        let normalized_tag = normalize_tag_name(tag_name);
        if normalized_tag.contains('-') {
            if is_ng_container(&normalized_tag)
                || is_ng_content(&normalized_tag)
                || is_ng_template(&normalized_tag)
            {
                return false;
            }

            if schema_metas
                .iter()
                .any(|schema| schema.name == CUSTOM_ELEMENTS_SCHEMA.name)
            {
                // Can't tell now as we don't know which properties a custom element will get
                // once it is instantiated
                return true;
            }
        }

        self.element_properties(&normalized_tag)
            .contains_key(prop_name)
    }

    fn has_element(&self, tag_name: &str, schema_metas: &[SchemaMetadata]) -> bool {
        if schema_metas
            .iter()
            .any(|schema| schema.name == NO_ERRORS_SCHEMA.name)
        {
            return true;
        }

        let normalized_tag = normalize_tag_name(tag_name);
        if normalized_tag.contains('-') {
            if is_ng_container(&normalized_tag)
                || is_ng_content(&normalized_tag)
                || is_ng_template(&normalized_tag)
            {
                return true;
            }

            if schema_metas
                .iter()
                .any(|schema| schema.name == CUSTOM_ELEMENTS_SCHEMA.name)
            {
                // Allow any custom elements
                return true;
            }
        }

        self.schema.contains_key(&normalized_tag)
    }

    /// Returns the security context for the given property on the given DOM tag.
    ///
    /// Tag and property name are statically known and cannot change at runtime, i.e. it is not
    /// possible to bind a value into a changing attribute or tag name.
    ///
    /// The filtering is based on a list of allowed tags|attributes. All attributes in the schema
    /// above are assumed to have the 'NONE' security context, i.e. that they are safe inert
    /// string values. Only specific well known attack vectors are assigned their appropriate
    /// context.
    fn security_context(
        &self,
        tag_name: &str,
        prop_name: &str,
        is_attribute: bool,
    ) -> SecurityContext {
        // NB: For security purposes, use the mapped property name, not the attribute name.
        let prop_name = if is_attribute {
            self.get_mapped_prop_name(prop_name)
        } else {
            prop_name
        };

        let (ns, name) = split_ns_name_lenient(tag_name);
        check_security_context(name, prop_name, ns)
    }

    fn all_known_element_names(&self) -> Vec<&str> {
        self.schema.keys().map(String::as_str).collect()
    }

    fn get_mapped_prop_name<'a>(&self, prop_name: &'a str) -> &'a str {
        attr_to_prop(prop_name).unwrap_or(prop_name)
    }

    fn get_default_component_element_name(&self) -> &str {
        "ng-component"
    }

    fn validate_property(&self, name: &str) -> ValidationResult {
        if name.starts_with(':') {
            return ValidationResult {
                error: true,
                msg: Some(format!(
                    "Invalid property name '{name}'. Property names cannot start with a colon."
                )),
            };
        }
        let local_name = match name.rfind(':') {
            Some(colon_idx) => &name[colon_idx + 1..],
            None => name,
        };
        if !local_name.to_lowercase().starts_with("on") {
            return ValidationResult::default();
        }
        let event = local_name.get(2..).unwrap_or_default();
        let msg = format!(
            "Binding to event property '{name}' is disallowed for security reasons, \
             please use ({event})=...\
             \nIf '{name}' is a directive input, make sure the directive is imported by the \
             current module."
        );
        ValidationResult {
            error: true,
            msg: Some(msg),
        }
    }

    fn validate_attribute(&self, name: &str) -> ValidationResult {
        if name.starts_with(':') {
            return ValidationResult {
                error: true,
                msg: Some(format!(
                    "Invalid attribute name '{name}'. Attribute names cannot start with a colon."
                )),
            };
        }
        let local_name = match name.rfind(':') {
            Some(colon_idx) => &name[colon_idx + 1..],
            None => name,
        };
        if !local_name.to_lowercase().starts_with("on") {
            return ValidationResult::default();
        }
        let event = local_name.get(2..).unwrap_or_default();
        let msg = format!(
            "Binding to event attribute '{name}' is disallowed for security reasons, \
             please use ({event})=..."
        );
        ValidationResult {
            error: true,
            msg: Some(msg),
        }
    }

    fn normalize_animation_style_property(&self, prop_name: &str) -> String {
        dash_case_to_camel_case(prop_name)
    }

    fn normalize_animation_style_value(
        &self,
        camel_case_prop: &str,
        user_provided_prop: &str,
        val: StyleValue<'_>,
    ) -> NormalizedStyleValue {
        let mut unit = "";
        let str_val = match val {
            StyleValue::String(val) => js_trim(val).to_string(),
            StyleValue::Number(val) => js_number_to_string(val),
        };
        let mut error_msg = None;

        // `val !== 0 && val !== '0'`.
        let is_zero = match val {
            StyleValue::Number(val) => val == 0.0,
            StyleValue::String(val) => val == "0",
        };
        if is_pixel_dimension_style(camel_case_prop) && !is_zero {
            match val {
                StyleValue::Number(_) => unit = "px",
                StyleValue::String(val) => {
                    // `val.match(/^[+-]?[\d\.]+([a-z]*)$/)` with an empty unit group.
                    if number_with_unit_suffix(val) == Some("") {
                        error_msg = Some(format!(
                            "Please provide a CSS unit value for {user_provided_prop}:{val}"
                        ));
                    }
                }
            }
        }
        NormalizedStyleValue {
            error: error_msg,
            value: format!("{str_val}{unit}"),
        }
    }
}

/// Matches `/^[+-]?[\d\.]+([a-z]*)$/` against `val`, returning the unit group.
fn number_with_unit_suffix(val: &str) -> Option<&str> {
    let rest = val.strip_prefix(['+', '-']).unwrap_or(val);
    let unit = rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
    if unit.len() == rest.len() {
        return None;
    }
    unit.chars().all(|c| c.is_ascii_lowercase()).then_some(unit)
}

/// `_isPixelDimensionStyle`.
fn is_pixel_dimension_style(prop: &str) -> bool {
    matches!(
        prop,
        "width"
            | "height"
            | "minWidth"
            | "minHeight"
            | "maxWidth"
            | "maxHeight"
            | "left"
            | "top"
            | "bottom"
            | "right"
            | "fontSize"
            | "outlineWidth"
            | "outlineOffset"
            | "paddingTop"
            | "paddingLeft"
            | "paddingBottom"
            | "paddingRight"
            | "marginTop"
            | "marginLeft"
            | "marginBottom"
            | "marginRight"
            | "borderRadius"
            | "borderWidth"
            | "borderTopWidth"
            | "borderLeftWidth"
            | "borderRightWidth"
            | "borderBottomWidth"
            | "textIndent"
    )
}
