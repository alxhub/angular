# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "target": "es2022",
    "lib": ["es2022", "dom"]
  },
  "files": ["listener.directive.ts"]
}
```

# /constants.ts
```ts
export const ARGS = ['$event.target'];
export const KEY_ARG = '$event.key';
export const PREFIXED_ARGS = [`${KEY_ARG}.length`];
export const NOT_AN_ARRAY = '$event';
export const NOT_A_STRING = [42];
```

# /listener.directive.ts
```ts
import { Directive, HostListener } from '@angular/core';
import { ARGS, KEY_ARG, NOT_AN_ARRAY, NOT_A_STRING, PREFIXED_ARGS } from './constants';

@Directive({ selector: '[listener]' })
export class ListenerDirective {
  @HostListener('click', ARGS)
  onClick(target: EventTarget) {}

  @HostListener('keydown', [KEY_ARG, '$event'])
  onKeydown(key: string, event: KeyboardEvent) {}

  @HostListener('keyup', PREFIXED_ARGS)
  onKeyup(length: number) {}

  @HostListener('focus', NOT_AN_ARRAY)
  onFocus() {}

  @HostListener('blur', NOT_A_STRING)
  onBlur() {}
}
```
