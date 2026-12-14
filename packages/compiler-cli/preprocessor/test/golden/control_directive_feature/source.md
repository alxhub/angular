# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["control.ts"]
}
```

# /control.ts
```ts
import {Component, Directive, OnChanges, ɵControlDirectiveHost as ControlDirectiveHost} from '@angular/core';

// A control directive that names a pass-through input in its `ɵngControlCreate` parameter
// type: ngtsc emits `ɵɵControlFeature('value')`.
@Directive({selector: '[passThroughControl]'})
export class PassThroughControl {
  ɵngControlCreate(host: ControlDirectiveHost<'value'>): void {}
}

// No type argument on the host parameter: `ɵɵControlFeature(null)`. The feature comes after
// `ɵɵNgOnChangesFeature`, as in upstream `addFeatures`.
@Directive({selector: '[plainControl]'})
export class PlainControl implements OnChanges {
  ngOnChanges(): void {}
  ɵngControlCreate(host: ControlDirectiveHost): void {}
}

// No parameter at all: still a control directive, with no pass-through input.
@Component({selector: 'control-cmp', template: '<input>'})
export class ControlCmp {
  ɵngControlCreate(): void {}
}

// A static `ɵngControlCreate` does not make a control directive.
@Directive({selector: '[staticControl]'})
export class StaticControl {
  static ɵngControlCreate(): void {}
}
```
