import {Component} from '@angular/core';
import {GreetingComponent} from './greeting.component';
import {ListComponent} from './list.component';

@Component({
  selector: 'app-root',
  imports: [GreetingComponent, ListComponent],
  template: `
    <h1 i18n="site header|An introduction header for this sample@@introductionHeader">Hello i18n!</h1>
    <p i18n>Updated {minutes, plural, =0 {just now} =1 {one minute ago} other {{{minutes}} minutes ago}}</p>
    <img [src]="logo" i18n-title title="Angular logo" alt="logo"/>
    <app-greeting></app-greeting>
    <app-list></app-list>
    <span i18n="@@duplicateId">Shared</span>
  `,
})
export class AppComponent {
  minutes = 0;
  logo = '';
}
