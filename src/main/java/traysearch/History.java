package traysearch;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.StringReader;
import java.security.InvalidAlgorithmParameterException;
import java.security.InvalidKeyException;
import java.security.NoSuchAlgorithmException;
import java.util.Iterator;
import java.util.LinkedList;

import javax.crypto.BadPaddingException;
import javax.crypto.Cipher;
import javax.crypto.IllegalBlockSizeException;
import javax.crypto.NoSuchPaddingException;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONTokener;

import traysearch.file.FileAutocompleter;

public class History implements Iterable<Suggestion>
{
    public final static File TRAY_SEARCH_HISTORY_FILE = 
            FileAutocompleter.getFileFromText("%APPDATA%\\TraySearch\\History.bin");

    private final static String PASSWORD = "6864805311";
    
    private LinkedList<Suggestion> history = new LinkedList<Suggestion>();

    public void remove(Suggestion suggestion)
    {
        this.history.remove(suggestion);
        
        this.saveHistory();
    }   

    public void addFirst(Suggestion suggestion)
    {
        this.history.remove(suggestion);
        
        if (suggestion.canBeSavedInHistory())
            this.history.addFirst(suggestion);
        
        this.saveHistory();
    }   

    public boolean contains(Suggestion suggestion)
    {
        return this.history.contains(suggestion);
    }

    @Override
    public Iterator<Suggestion> iterator()
    {
        return this.history.iterator();
    }

    public void loadHistory()
    {
        System.out.println("Loading history...");
        
        this.history.clear();

        JSONArray array = null;
        
        try (FileInputStream fw = new FileInputStream(TRAY_SEARCH_HISTORY_FILE))
        {
            ByteArrayOutputStream message = new ByteArrayOutputStream();
            
            Encryptor.runCipher(PASSWORD, Cipher.DECRYPT_MODE, fw, message, -1);
            
            array = new JSONArray(new JSONTokener(new StringReader(message.toString("UTF-8"))));
        }
        catch (InvalidKeyException | NoSuchAlgorithmException
                | NoSuchPaddingException
                | InvalidAlgorithmParameterException
                | IllegalBlockSizeException | BadPaddingException 
                | JSONException | IOException e)
        {
            // Do nothing
        }
        
        if (array != null)
        {
            for (int i = 0; i < array.length(); i ++)
                this.history.add(Suggestion.fromJSON(array.getJSONObject(i)));
        }
    }     
    public void saveHistory()
    {
        System.out.println("Saving history...");
        
        JSONArray array = new JSONArray();
        
        for (Suggestion o : this.history)
            array.put(o.toJSON());

        try (FileOutputStream fw = new FileOutputStream(TRAY_SEARCH_HISTORY_FILE))
        {
            ByteArrayInputStream message = new ByteArrayInputStream(array.toString(4).getBytes("UTF-8"));
            
            Encryptor.runCipher(PASSWORD, Cipher.ENCRYPT_MODE, message, fw, -1);
        }
        catch (InvalidKeyException | NoSuchAlgorithmException
                | NoSuchPaddingException
                | InvalidAlgorithmParameterException
                | IllegalBlockSizeException | BadPaddingException 
                | JSONException | IOException e)
        {
            // Do nothing
        }
    }

    public void clear()
    {
        this.history.clear();
        
        TRAY_SEARCH_HISTORY_FILE.delete();
    }
    

}
