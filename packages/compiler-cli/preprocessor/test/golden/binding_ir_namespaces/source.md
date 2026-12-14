# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["namespaces.ts"]
}
```

# /namespaces.ts
```ts
import { Component, Directive, Input } from '@angular/core';

@Directive({ selector: '[appIf]' })
export class AppIf {
  @Input() appIf: unknown;
}

// Elements take the namespace the HTML parser resolved into their name (`:svg:rect`), and
// `ɵɵnamespaceSVG` / `ɵɵnamespaceMathML` / `ɵɵnamespaceHTML` are emitted whenever the next
// element's namespace changes. `foreignObject` children are back in HTML.
@Component({
  selector: 'svg-cmp',
  template: `
    <svg viewBox="0 0 10 10" xmlns:xlink="http://www.w3.org/1999/xlink">
      <a xlink:href="https://angular.dev" [attr.xlink:title]="title">
        <rect width="10" [attr.height]="height" class="box" style="fill: red"></rect>
      </a>
      <use [attr.xlink:href]="href"></use>
      <foreignObject>
        <div title="html again"><span>{{ title }}</span></div>
      </foreignObject>
      <circle r="1"></circle>
    </svg>
    <math><mi mathvariant="bold">x</mi></math>
    <p>html</p>
  `,
})
export class SvgCmp {
  title = 'title';
  height = 4;
  href = '#shape';
}

// A structural template on an SVG element keeps the namespace: its function is named after the
// prefixed tag, and its view starts by switching to SVG.
@Component({
  selector: 'svg-template-cmp',
  imports: [AppIf],
  template: `
    <svg>
      <g *appIf="show" class="group"><line x1="0"></line></g>
      <ng-template #tpl><text>inline</text></ng-template>
      @if (show) {
        <circle r="2"></circle>
      }
    </svg>
    @if (show) {
      <svg:svg data-root="yes"></svg:svg>
    } @else {
      <math></math>
    }
  `,
})
export class SvgTemplateCmp {
  show = true;
}
```
