import {Component} from '@angular/core';

// Lazily loaded from the second root, so it is listed before this file.
export const lazy = () => import('./lazy');

@Component({
  selector: 'edge-a',
  template: `<p i18n="@@123">Numeric custom id</p>
<p i18n="@@42">Another numeric id</p>
<p i18n>Ünïcödé — “quotes” &lt;tag&gt; 'apos' &amp; 😀 text</p>
<p i18n>Line\r\nwith CRLF and tab\tchar</p>
<div i18n>
  <div i18n>Nested translatable section is an error, dropping the whole template</div>
</div>`,
})
export class A {}

@Component({
  selector: 'edge-a2',
  template: `<p i18n="meaning only|">Meaning with empty description</p>
<p i18n="|description only">Description only</p>
<p i18n="a|b|c@@id1@@id2">Many separators</p>
<p i18n="  spaced @@ spaced-id  ">Spaced meta</p>
<p i18n>{count, plural, =0 {zero} =1 {one} other {more}}</p>
<p i18n><!-- comment -->{count, select, a {A} other {B}}</p>
<span i18n-title title="" i18n-alt alt="   "></span>
<ng-template i18n>Template content <span i18n-title title="attr in section">x</span></ng-template>
@switch (v) { @case (1) { <span i18n>case one</span> } @default { <span i18n>default</span> } }
@defer { <span i18n>deferred</span> } @placeholder { <span i18n>placeholder</span> }
<div i18n>@switch (v) { @case (1) { one } @default { other } }</div>
<div i18n>Text <hr/> after rule <img src="x"/> <br> end</div>
<my-cmp i18n>Custom element <my-child>child</my-child></my-cmp>
<div i18n>{{ a }}{{ a }}{{ b }}</div>`,
})
export class A2 {
  count = 0;
  v = 1;
}
