package traysearch;

public interface Autocompleter
{
    void publishSuggestions(Suggestion ... suggestions);

    boolean isCurrentSuggestion(Suggestion suggestions);

    boolean isAnySuggestion(Class<? extends Suggestion> clazz);
    
    boolean containsAnySuggestion();
    
    boolean wasCancelled();
    
    boolean wasDeprecated();
}
