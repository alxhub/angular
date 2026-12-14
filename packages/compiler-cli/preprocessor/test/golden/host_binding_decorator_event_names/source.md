# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["dirs.ts"]
}
```

# /dirs.ts
```ts
import { Directive, HostBinding } from '@angular/core';

@Directive({ selector: '[test1]' })
export class Dir1 {
  @HostBinding('attr.onclick') onClick = 'alert(1)';
}

@Directive({ selector: '[test2]' })
export class Dir2 {
  @HostBinding('onclick') onClickProp = 'alert(1)';
  @HostBinding('attr.title') title = 'kept';
}

@Directive({ selector: '[test3]' })
export class Dir3 {
  @HostBinding('class.hover:online') isOnline = true;
  @HostBinding('style.color:only') colorOnly = 'red';
}
```
