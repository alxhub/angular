# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["defer_control.ts"]
}
```

# /defer_control.ts
```ts
import { Component } from '@angular/core';

// Upstream ingestDeferBlock ingests hydrate, then main, then prefetch triggers, each in the fixed
// order idle, immediate, timer, hover, interaction, viewport, never, when; the default `idle`
// trigger is appended after all of them when there is no main trigger.
@Component({
  selector: 'defer-order-cmp',
  template: `
    <button #btn></button>
    @defer (prefetch when a; when b; hydrate when c; on viewport, timer(1s), idle; prefetch on hover(btn), immediate) {
      main
    } @placeholder {
      <span>placeholder</span>
    }
    @defer (prefetch on idle; prefetch when a) {
      default idle
    }
    @defer (hydrate on interaction; when b) {
      when only
    }
  `,
})
export class DeferOrderCmp {
  a = true;
  b = true;
  c = true;
}

// `ɵɵcontrol` ops use no variable slots (upstream ControlOp has no ConsumesVars trait).
@Component({
  selector: 'control-vars-cmp',
  template: `
    <input [formField]="field" [title]="title" />
    <input [ngModel]="value" />
    <span>{{ title }} {{ value }}</span>
  `,
})
export class ControlVarsCmp {
  field: any;
  title = '';
  value = '';
}
```
