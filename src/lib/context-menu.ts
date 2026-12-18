export type CtxMenuItem = {
	id?: string;
	label?: string;
	separator?: boolean;
	checked?: boolean;
	disabled?: boolean;
	children?: CtxMenuItem[];
};
