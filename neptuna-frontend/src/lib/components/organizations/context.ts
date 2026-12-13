import { createContext } from 'svelte';
import type { Organization } from '#lib/api/generated/schemas/organization.ts';

type OrganizationContext = {
    readonly organization: Organization;
    set: (organization: Organization) => Promise<void>;
};

type OrganizationStateProps = {
    get: () => Organization;
    set: OrganizationContext['set'];
};

export const [getOrganizationContext, setOrganizationContext] =
    createContext<OrganizationContext>();

export function createOrganizationContext(props: OrganizationStateProps) {
    setOrganizationContext({
        get organization() {
            return props.get();
        },
        set: props.set,
    });
}
