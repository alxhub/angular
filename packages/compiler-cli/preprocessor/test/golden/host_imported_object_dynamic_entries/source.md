# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "target": "es2022",
    "lib": ["es2022", "dom"]
  },
  "files": ["host.directive.ts"]
}
```

# /host.ts
```ts
function role(): string {
  const value = 'button';
  return value;
}

export const STATIC_HOST = {
  '[attr.static]': 'value',
  '(click)': 'onClick()',
};

export const BINDING_HOST = {
  '[attr.x]': role(),
};

export const ATTRIBUTE_HOST = {
  'role': String('button'),
};
```

# /host.directive.ts
```ts
import { Directive } from '@angular/core';
import { ATTRIBUTE_HOST, BINDING_HOST, STATIC_HOST } from './host';

@Directive({ selector: '[static-host]', host: STATIC_HOST })
export class StaticHostDirective {
  value = '';
  onClick() {}
}

@Directive({ selector: '[binding-host]', host: BINDING_HOST })
export class BindingHostDirective {}

@Directive({ selector: '[attribute-host]', host: ATTRIBUTE_HOST })
export class AttributeHostDirective {}
```
