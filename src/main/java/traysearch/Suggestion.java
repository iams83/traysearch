package traysearch;

import java.awt.Color;
import java.awt.event.KeyEvent;
import java.awt.event.MouseEvent;
import java.lang.reflect.InvocationTargetException;

import traysearch.rsrc.Resources;
import javax.swing.Icon;
import javax.swing.JPopupMenu;

import org.json.JSONException;
import org.json.JSONObject;

abstract public class Suggestion
{
    static public class NoSuggestion extends Suggestion
    {
        public NoSuggestion(String displayString, Icon icon)
        {
            super(displayString, icon);
            
            this.color = Color.gray;
            this.background = new Color(250, 250, 190);
        }

        public NoSuggestion(JSONObject o)
        {
            super(o);
            
            this.color = Color.gray;
            this.background = new Color(250, 250, 190);
        }
        
        @Override
        public JSONObject toJSON()
        {
            JSONObject o = super.toJSON();
            
            return o;
        }
        
        @Override
        public void run(Modifier modifier, SuggestionObserver observer)
        {
            // Do nothing
        }

        @Override
        public void fillSuggestionPopup(JPopupMenu popup, SuggestionObserver observer)
        {
            // Do nothing
        }
        
        @Override
        public boolean equals(Object o)
        {
            return this == o;
        }

        @Override
        public String getHintText()
        {
            return null;
        }

        @Override
        public Suggestion expand(String displayString)
        {
            // Do nothing
            
            return null;
        }
    }
    
    public enum Modifier
    {
        NONE, CONTROL, SHIFT, ALT, SHIFT_ALT, SHIFT_CONTROL;

        public static Modifier valueOf(KeyEvent e)
        {
        	if (e.isShiftDown() && e.isControlDown())
                return Modifier.SHIFT_CONTROL;
            
            if (e.isShiftDown() && e.isAltDown())
                return Modifier.SHIFT_ALT;
            
            if (e.isControlDown())
                return Modifier.CONTROL;

            if (e.isShiftDown())
                return Modifier.SHIFT;
            
            if (e.isAltDown())
                return Modifier.ALT;

            return Modifier.NONE;
        }

        public static Modifier valueOf(MouseEvent e)
        {
        	if (e.isShiftDown() && e.isControlDown())
                return Modifier.SHIFT_CONTROL;
            
            if (e.isShiftDown() && e.isAltDown())
                return Modifier.SHIFT_ALT;
            
            if (e.isControlDown())
                return Modifier.CONTROL;
            
            if (e.isShiftDown())
                return Modifier.SHIFT;
            
            if (e.isAltDown())
                return Modifier.ALT;

            return Modifier.NONE;
        }
    }
    
    final public String displayString;
    final public Icon icon;
    public Color color, background;

    public Suggestion(JSONObject jsonObject) throws JSONException
    {
        this.displayString = jsonObject.getString("displayString");
        
        this.icon = Resources.deserializeIcon(jsonObject.getString("icon"));
    }

    public JSONObject toJSON()
    {
        JSONObject object = new JSONObject();
        
        object.put("class", this.getClass().getName());
        
        object.put("displayString", this.displayString);
        
        object.put("icon", Resources.serializeIcon(this.icon));
        
        return object;
    }
    
    static public Suggestion fromJSON(JSONObject jsonObject)
    {
        try
        {
            String className = jsonObject.getString("class");
            
            @SuppressWarnings("unchecked")
            Class<? extends Suggestion> clazz = (Class<? extends Suggestion>) Class.forName(className);
            
            return clazz.getConstructor(JSONObject.class).newInstance(jsonObject);
        }
        catch (InstantiationException | IllegalAccessException
                | IllegalArgumentException | InvocationTargetException
                | NoSuchMethodException | SecurityException | ClassNotFoundException e)
        {
            e.printStackTrace(System.err);
            
            return null;
        }
    }
    
    public Suggestion(String displayString, Icon icon)
    {
        this.displayString = displayString;
        this.icon = icon;
    }
    
    @Override
    public boolean equals(Object o)
    {
        throw new AssertionError("This code should never be reached: " + this.getClass().getName());
    }
    
    abstract public void run(Modifier modifier, SuggestionObserver observer);

    abstract public void fillSuggestionPopup(JPopupMenu popup, SuggestionObserver observer);

    abstract public String getHintText();

    abstract public Suggestion expand(String displayString);

    public boolean canBeSavedInHistory()
    {
        return true;
    }
    
    public boolean canBeUsedForTabs()
    {
        return true;
    }

    public Suggestion historySuggestion(String text)
    {
        if (this.displayString.length() > text.length() &&
            this.displayString.toLowerCase().startsWith(text.toLowerCase()))
        {
            return this;
        }
        
        return null;
    }

    public Suggestion completeSuggestion()
    {
        return this;
    }
    
    @Override
    public String toString()
    {
        return this.displayString;
    }
}
