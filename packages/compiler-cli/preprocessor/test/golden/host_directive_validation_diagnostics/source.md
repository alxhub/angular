# /tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["host.ts"]
}
```

# /parts.ts

```ts
import {Component, Directive, input} from '@angular/core';

@Directive({selector: '[legacy]', standalone: false})
export class LegacyDir {}

@Component({selector: 'cmp', template: ''})
export class SomeCmp {}

@Directive({})
export class Tooltip {
  message = input('');
  required = input.required<string>();
}
```

# /host.ts

```ts
import {Directive} from '@angular/core';
import {LegacyDir, SomeCmp, Tooltip} from './parts';

@Directive({
  selector: '[non-standalone-host]',
  // NG2014: host directives must be standalone.
  hostDirectives: [LegacyDir],
})
export class NonStandaloneHost {}

@Directive({
  selector: '[component-host]',
  // NG2015: a component cannot be a host directive.
  hostDirectives: [SomeCmp],
})
export class ComponentHost {}

@Directive({
  selector: '[binding-host]',
  // NG2017: `missing` is not an input of Tooltip; NG2019: `required` must be exposed.
  hostDirectives: [{directive: Tooltip, inputs: ['missing']}],
})
export class BindingHost {}
```
