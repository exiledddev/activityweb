import { Dialog as DialogPrimitive } from 'bits-ui';
import Content from './dialog-content.svelte';
import Description from './dialog-description.svelte';
import Footer from './dialog-footer.svelte';
import Body from './dialog-body.svelte';
import Header from './dialog-header.svelte';
import Overlay from './dialog-overlay.svelte';
import Title from './dialog-title.svelte';

const Root = DialogPrimitive.Root;
const Trigger = DialogPrimitive.Trigger;
const Close = DialogPrimitive.Close;

export {
	Root, Trigger, Close, Content, Body, Description, Footer, Header, Overlay, Title,
	Root as Dialog, Trigger as DialogTrigger, Close as DialogClose, Content as DialogContent,
	Description as DialogDescription, Footer as DialogFooter, Header as DialogHeader, Title as DialogTitle
};
